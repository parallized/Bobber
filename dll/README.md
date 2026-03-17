# export.dll

这个目录包含 `export.dll` 的完整源码与本地构建链路。

## 本地构建

```bash
pnpm build:dll
```

该命令会：

1. 使用 Rust 生成 `dll/target/release/export.dll`
2. 自动同步到 `resources/export.dll`

## 导出接口

- `StartCore`
- `RestartCore`
- `GetDeviceCount`
- `GetDeviceName`
- `SelectDevice`
- `GetPeakValue`
- `PressKey`
- `TestStructFunction`
- `TestArrayFunction`
- `TestLogCoreInfo`

## 实现说明

- 音频设备枚举与峰值读取基于 Windows Core Audio（WASAPI）
- 按键注入基于 `SendInput`
- 导出名称与 Electron 主进程当前使用的 `koffi` 签名保持一致
