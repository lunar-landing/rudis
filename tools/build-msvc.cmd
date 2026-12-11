@echo off
rem MSVC 工具链 release 构建：gnu 工具链缺 as.exe 会导致 windows-sys raw-dylib 链接失败
call "C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvars64.bat" >nul
cargo +stable-x86_64-pc-windows-msvc build --release --target x86_64-pc-windows-msvc
