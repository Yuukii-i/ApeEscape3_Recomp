@echo off
setlocal
cd /d C:\ApeEscape3_Recomp
call "C:\Program Files\Microsoft Visual Studio\18\Community\VC\Auxiliary\Build\vcvars64.bat" >nul 2>&1
if errorlevel 1 (
    echo Failed to initialize VS environment
    exit /b 1
)
if not exist build mkdir build
cl /nologo /std:c++20 /O2 /EHsc /W3 /IPS2Recomp\ps2xRuntime\src\lib\render tools\scenery_test.cpp PS2Recomp\ps2xRuntime\src\lib\render\rd_scenery_decode.cpp /Febuild\scenery_test.exe /Fo%TEMP%\
exit /b %ERRORLEVEL%
