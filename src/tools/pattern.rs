use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use regex::Regex;

// 使用 Mutex 保护的 HashMap 来缓存编译后的正则表达式
fn regex_cache() -> &'static Mutex<HashMap<String, Regex>> {
    static CACHE: OnceLock<Mutex<HashMap<String, Regex>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

/// glob 模式编译为正则（redis stringmatchlen 语义）：
/// `*` 任意长、`?` 单字符、`[...]` 字符类（支持 `^` 否定），其余字符——
/// 包括 `{ ( + . $ |)` 等正则元字符——一律按字面量匹配；整键全匹配（`^$` 锚定）。
/// Err = 模式不可编译（如未闭合的 `[`）。调用方必须把 Err 转成带内错误帧回客户端
/// （`ERR value is not a valid Glob-style pattern`），严禁 unwrap panic 进 DB actor（B14）。
fn compile_pattern(pattern: &str) -> Result<Regex, ()> {
    // 缓存命中
    if let Some(regex) = regex_cache().lock().unwrap().get(pattern) {
        return Ok(regex.clone());
    }
    let regex_pattern = convert_pattern(pattern).ok_or(())?;
    let regex = Regex::new(&regex_pattern).map_err(|_| ())?;
    regex_cache().lock().unwrap().insert(pattern.to_string(), regex.clone());
    Ok(regex)
}

/// 编译为可复用的匹配闭包（供 SCAN 族过滤与 KEYS 使用）
pub fn glob_matcher(pattern: &str) -> Result<Box<dyn Fn(&str) -> bool + Send>, ()> {
    let regex = compile_pattern(pattern)?;
    Ok(Box::new(move |key| regex.is_match(key)))
}

/// 单键匹配便捷入口
pub fn is_match(key: &str, pattern: &str) -> Result<bool, ()> {
    Ok(compile_pattern(pattern)?.is_match(key))
}

/// glob → 锚定正则；None = 模式非法（未闭合的 [...]）
fn convert_pattern(pattern: &str) -> Option<String> {
    let mut out = String::from("^");
    let mut chars = pattern.chars().peekable();
    while let Some(p) = chars.next() {
        match p {
            '*' => out.push_str(".*"),
            '?' => out.push('.'),
            '\\' => {
                // redis glob：反斜杠使下一字符按字面量匹配
                let n = chars.next()?;
                out.push_str(&regex::escape(&n.to_string()));
            }
            '[' => {
                let negated = if chars.peek() == Some(&'^') {
                    chars.next();
                    true
                } else {
                    false
                };
                // 空 class（紧随 ']'）：正集=空集永假 / 负集=任一字符（redis stringmatchlen 同语义；
                // Rust 正则不允许空的 `[]`，须改写为等价形态）
                if chars.peek() == Some(&']') {
                    chars.next();
                    if negated {
                        out.push('.');
                    } else {
                        out.push_str("[^\\x00-\\x{10FFFF}]");
                    }
                } else {
                    // 类内容原样搬运直到 ']'（[a-z]、[abc]、[^0-9] 等正则类语法天然兼容）；
                    // 未闭合 → None，由调用方回 ERR
                    out.push('[');
                    if negated {
                        out.push('^');
                    }
                    let mut closed = false;
                    while let Some(ch) = chars.next() {
                        out.push(ch);
                        if ch == ']' {
                            closed = true;
                            break;
                        }
                    }
                    if !closed {
                        return None;
                    }
                }
            }
            _ => out.push_str(&regex::escape(&p.to_string())),
        }
    }
    out.push('$');
    Some(out)
}
