# Build instructions for Windows 64-bit

- [Prepare folder](#prepare-folder)
- [Install third party software](#install-third-party-software)
- [Initialize terminal](#initialize-terminal)
- [Clone source code and prepare libraries](#clone-source-code-and-prepare-libraries)
- [Build the project](#build-the-project)
- [Troubleshooting](#troubleshooting)

## Prepare folder

The build is done in **Visual Studio 2026** with **10.0.26100.0** SDK version.

Make sure you have these components installed with Visual Studio:

- MSVC v143 - VS 2022 C++ x64/x86 build tools (v14.44-17.14)
- C++ MFC v14.44 (x86 & x64)
- C++ ATL v14.44 (x86 & x64) for the optional Breakpad symbol exporter. Skip that exporter with `set SKIP_DUMPSYMS=1` when building the client without ATL.
- Windows 11 SDK (10.0.26100.0)

Choose an empty folder for the future build, for example **D:\\TBuild**. It will be named ***BuildPath*** in the rest of this document. Create two folders there, ***BuildPath*\\ThirdParty** and ***BuildPath*\\Libraries**.

## Install third party software

* Download **Python 3.10** installer from [https://www.python.org/downloads/](https://www.python.org/downloads/) and install it with adding to PATH.
* Download **Git** installer from [https://git-scm.com/download/win](https://git-scm.com/download/win) and install it.

## Initialize terminal

Before preparing libraries and running build commands, initialize the Visual Studio environment for your target architecture.
The default modern toolset from Visual Studio 2026 (`v145`) does not support Windows 7, so x64 builds of BarneGram Desktop must use `-vcvars_ver=14.44` (`v144.4`, based on `v143` with Windows 7 support).

For Visual Studio installation:

    %comspec% /k "C:\Program Files\Microsoft Visual Studio\18\Community\VC\Auxiliary\Build\vcvars64.bat" -vcvars_ver=14.44

For Visual Studio Build Tools installation:

    %comspec% /k "C:\Program Files (x86)\Microsoft Visual Studio\18\BuildTools\VC\Auxiliary\Build\vcvars64.bat" -vcvars_ver=14.44

For `winarm` (ARM64, on an ARM64 host), initialize the toolset used for the application build, for example:

    %comspec% /k "C:\Program Files\Microsoft Visual Studio\18\Community\VC\Auxiliary\Build\vcvarsall.bat" arm64 -vcvars_ver=14.52

MSVC 19.52 before 19.52.37025 generates incorrect ARM64 FFmpeg code ([issue #31570](https://github.com/telegramdesktop/tdesktop/issues/31570)). With those versions, dependency preparation automatically selects the 14.51 toolset for FFmpeg alone. Install the 14.51 ARM64 build tools in the same Visual Studio instance; MSVC 19.51.36256 has been verified. Other dependencies and the application keep the terminal's selected toolset. Fixed 19.52 versions build FFmpeg with the selected toolset as well.

Run dependency preparation and accept the FFmpeg rebuild, then rebuild BarneGram. The ARM64 FFmpeg cache includes the compiler actually used for FFmpeg, so an existing library built by the affected compiler is not reused automatically. Keep FFmpeg's default non-LTO compilation and use the newer toolset for the final application link when mixing compiler versions.

Run both `Clone source code and prepare libraries` and `Build the project` sections in the terminal initialized with one of the commands above.

## Clone source code and prepare libraries

In the initialized terminal, go to ***BuildPath*** and run

    git clone --recursive https://github.com/Barn4FN/BarneGram.git tdesktop
    tdesktop\Telegram\build\prepare\win.bat

## Build the project

Set `TDESKTOP_API_ID` and `TDESKTOP_API_HASH` in your environment using
your [application credentials](api_credentials.md). Go to
`BuildPath\tdesktop\Telegram` and run

    configure.bat x64 -D TDESKTOP_API_ID=%TDESKTOP_API_ID% -D TDESKTOP_API_HASH=%TDESKTOP_API_HASH%

For `winarm` (ARM64):

    configure.bat arm -T version=%VCToolsVersion% -D TDESKTOP_API_ID=%TDESKTOP_API_ID% -D TDESKTOP_API_HASH=%TDESKTOP_API_HASH%

* Open ***BuildPath*\\tdesktop\\out\\Telegram.slnx** in Visual Studio 2026
* Select Telegram project and press Build > Build Telegram (Debug and Release configurations)
* The result BarneGram.exe will be located in **D:\TBuild\tdesktop\out\Debug** (and **Release**)

## Troubleshooting

### Error building libvpx

Downgrade NASM in msys64 to 3.01.

### PDB API call failed

From the `tdesktop` folder, run the following command in PowerShell:

```powershell
@'
diff --git a/options_win.cmake b/options_win.cmake
index dd86342..857d5b7 100644
--- a/options_win.cmake
+++ b/options_win.cmake
@@ -34,2 +34,3 @@ if (MSVC)
         /MP     # Enable multi process build.
+        /FS
         /EHsc   # Catch C++ exceptions only, extern C functions never throw a C++ exception.
diff --git a/variables.cmake b/variables.cmake
index a1e77b7..9f816cb 100644
--- a/variables.cmake
+++ b/variables.cmake
@@ -28,4 +28,4 @@ set(CMAKE_CXX_SCAN_FOR_MODULES OFF CACHE BOOL "")
 set(CMAKE_MSVC_DEBUG_INFORMATION_FORMAT
-    "$<$<CONFIG:Debug>:ProgramDatabase>$<$<NOT:$<CONFIG:Debug>>:Embedded>"
-    CACHE STRING "")
+    "$<$<CONFIG:Debug,RelWithDebInfo>:ProgramDatabase>$<$<CONFIG:Release,MinSizeRel>:Embedded>"
+    CACHE STRING "" FORCE)
 set(CMAKE_MSVC_RUNTIME_LIBRARY "MultiThreaded$<$<CONFIG:Debug>:Debug>" CACHE STRING "")
'@ | git -C cmake apply -
```

## Package a BarneGram x64 installer

Open an x64 Visual Studio Native Tools prompt in a full Git checkout.
Install Inno Setup 6 and put its ISCC.exe on PATH. Set TDESKTOP_API_ID
and TDESKTOP_API_HASH in this shell using your Telegram application's own
credentials. Do not commit credentials or publish your CMake build directory.

~~~bat
python Telegram\build\build_barnegram.py --prepare --installer
~~~

Use --prepare for a fresh checkout. Omit it if the recursive submodules and
dependencies are already available. Pass --iscc with a full path if needed.
Without --installer, the script builds Debug only. With --installer, it
checks the resources, builds Debug followed by Release, and calls
Telegram/build/package_barnegram.ps1. The packaging step verifies the x64
payload and Windows version metadata before printing a SHA-256 digest.
The result is out/Release/BarneGram-1.1.0-x64-setup.exe. Nothing is installed
or published automatically.

Before publishing, check a clean Russian Windows profile offline, then
reconnect and switch to English and back. Check the QR and phone login screens,
BarneGram settings, active sessions with and without a custom device name,
and the Windows taskbar and Task Manager with unread messages. Upgrade a
test install in place and verify that Windows lists one BarneGram entry
with the new version and the profile is preserved.

## Build from Linux using GitHub Actions

Open [Windows builds](https://github.com/Barn4FN/BarneGram/actions/workflows/barnegram-windows.yml) and choose **Run workflow** on `main`. The job runs on a
GitHub-hosted Windows machine. No local Windows session is needed.

- **test** uses the built-in test API settings. Keep this installer for
  testing. The same option is available locally as --test-api.
- **release** uses the repository Actions secrets TDESKTOP_API_ID and
  TDESKTOP_API_HASH. Register the application at https://my.telegram.org
  and store its credentials in GitHub Settings → Secrets and variables →
  Actions. Do not put keys in a workflow input, commit, or issue.

The workflow tests the Rust modules and the MSVC interface, caches
dependencies, builds Debug and Release in parallel, packages the
installer, and checks installation, a second install and removal on the
temporary Windows runner. The resulting BarneGram-x64-test or
BarneGram-x64-release artifact contains the installer, its SHA256SUMS file
and the exact source COMMIT. Extract the artifact and run the following
command from the extracted directory on Linux.

~~~sh
sha256sum --check SHA256SUMS
~~~

Leave `publish_tag` empty to build only. To publish a release, the person
running the workflow must first create a tag on the selected commit and
a matching draft release. Select `release` and enter that tag in `publish_tag`.
Only the final publishing job can write releases. It requires both client
builds to pass, verifies the commit and uploaded file digests, and publishes
the draft. It never replaces existing assets or moves a tag.
