# LREM

从列表中移除与指定值相等的元素。`count` 参数决定移除的数量和方向：

- `count > 0`：从表头向表尾搜索，移除最多 `count` 个
- `count < 0`：从表尾向表头搜索，移除最多 `|count|` 个
- `count = 0`：移除所有与指定值相等的元素

移除后如果列表为空，键将被删除。

## Syntax

```
LREM key count value
```

## Return

Integer reply: 被移除元素的数量。

## Examples

```
redis> RPUSH mylist "hello" "world" "hello" "foo" "hello"
(integer) 5
redis> LREM mylist -2 "hello"
(integer) 2
redis> LRANGE mylist 0 -1
1) "hello"
2) "world"
3) "foo"
redis> LREM mylist 0 "hello"
(integer) 1
redis> LRANGE mylist 0 -1
1) "world"
2) "foo"
```
