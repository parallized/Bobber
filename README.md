# bobber

## Project Setup

### Install

```bash
$ pnpm install
```

### Development

```bash
$ pnpm dev
```

### Build

```bash
# For windows
$ pnpm build:win
```

### Build native DLL only

```bash
$ pnpm build:dll
```

`export.dll` 的源码位于 `dll/`，构建后会自动同步到 `resources/export.dll`，再参与 Electron 构建与打包。
