# ZenCord Desktop 0.2.0 — experimental migration preview

A self-contained Windows x64 desktop application and per-user installer. This release is a migration manager, **not a Discord client mod**. No Sunbird, Node.js, browser, .NET installation or administrative privileges are required to use it. It does not modify or attach to Discord, execute plugins, retrieve credentials, start at login, or install any third-party host.

1. Download ZenCord-Setup-x64.exe from the Desktop prerelease and verify SHA256SUMS.txt.
2. Run the installer or use the portable ZenCord.exe directly.
3. Import Vencord's settings.json locally. Filter the catalog; optionally export a sanitized plan to a new file. Original settings are never overwritten.
4. Uninstall from Windows Installed Apps. The app does not persist imported settings or write to Discord.

The binaries are experimental and unsigned. A checksum detects corruption, not authenticity; compare against the release page and inspect the source. Do not bypass security warnings. Compatibility mappings are research candidates, not claims of runnable plugins. The previous host-dependent prototypes remain in the repository but are not part of the Desktop runtime.

Build (Windows x64, .NET 8 SDK):
```powershell
dotnet run --project desktop/ZenCord.Tests -c Release
dotnet publish desktop/ZenCord.App -c Release -r win-x64 --self-contained true -p:PublishSingleFile=true -p:IncludeNativeLibrariesForSelfExtract=true -o desktop/out
```

The workflow builds and smoke-tests the portable application and compiles the installer using Inno Setup 6. Inno Setup is a build tool, not a requirement for users.

.NET runtime is distributed under the MIT license with its own third-party notices. See https://github.com/dotnet/runtime and https://github.com/dotnet/winforms. ZenCord's source is MIT. See docs/native-runtime-review.md for the remaining native client integration gate.
