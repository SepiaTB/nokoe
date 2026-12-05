# Building

How to build meeting-notes on each operating system, and where to find the release process. The decisions behind this are D23, D24, D41, D54 and D55 in [decisions.md](decisions.md).

| System | What you need | Guide |
|---|---|---|
| **macOS** | macOS 14.6 or later on Apple Silicon, Rust (stable), Node.js 22, the Xcode Command Line Tools and `cmake` | [building-macos.md](building-macos.md): building, installing, signing and permissions, development builds |
| **Windows** | Windows 10 (1809 or later) or 11, 64-bit, the Visual Studio C++ build tools, Rust, CMake, LLVM, Node.js 22 and Git | [building-windows.md](building-windows.md): building, installing and testing on a PC |
| **Linux** | Not supported yet. It builds (built and bundled into a `.deb` and an AppImage in Docker on Ubuntu 24.04, as the Build workflow does, D65; Ubuntu 22.04 is too old for the ONNX Runtime that `ort` downloads), but system audio capture with `cpal` (PipeWire or PulseAudio) is untested (D55). The system packages it needs are the ones `build.yml` installs | — |

## Releasing

Versions during development, the GitHub workflows, and how to publish a release from your Mac or with GitHub Actions: [releasing.md](releasing.md).

To work on the code (commands, structure, tests), see [development.md](development.md).
