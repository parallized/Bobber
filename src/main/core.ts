import { existsSync } from 'fs'
import { app } from 'electron'
import koffi from 'koffi'
import path from 'path'

export const useCore = () => {
  const resolveDllPath = () => {
    const packagedCandidates = [
      path.join(process.resourcesPath, 'app.asar.unpacked', 'resources', 'export.dll'),
      path.join(process.resourcesPath, 'resources', 'export.dll')
    ]

    const devCandidates = [
      path.resolve(__dirname, '../../dll/target/release/export.dll'),
      path.resolve(__dirname, '../../dll/target/debug/export.dll'),
      path.resolve(__dirname, '../../resources/export.dll')
    ]

    const candidates = app.isPackaged ? packagedCandidates : devCandidates
    const matched = candidates.find((candidate) => existsSync(candidate))

    if (!matched) {
      throw new Error(`export.dll not found. Checked: ${candidates.join(', ')}`)
    }

    return matched
  }

  const dllPath = resolveDllPath()
  const dll = koffi.load(dllPath)
  console.log('[core] Loaded DLL from:', dllPath)

  let coreLaunched = false
  const deviceInfo: {
    list: string[]
    selectedIdx: number
    count: number
  } = {
    list: [],
    selectedIdx: 0,
    count: 0
  }

  const getCoreLaunched = () => coreLaunched
  const setCoreLaunched = (state: boolean) => {
    coreLaunched = state
  }

  koffi.struct('TestStruct', {
    a: 'int',
    b: 'string'
  })

  // core
  const StartCore = dll.func('bool StartCore()')
  const RestartCore = dll.func('void RestartCore()')

  // device
  const GetDeviceCount = dll.func('int GetDeviceCount()')
  const GetDeviceName = dll.func('const char* GetDeviceName(int index)')
  const SelectDevice = dll.func('void SelectDevice(int)')
  const GetPeakValue = dll.func('float GetPeakValue()')

  // key input
  const PressKey = dll.func('void PressKey(int)')
  console.log('[core] PressKey function exported:', typeof PressKey === 'function')

  const Debug = () => {
    // 修改对象
    // const func = dll.func('void TestStructFunction(_Inout_ TestStruct* structPtr) ')
    // const test = {
    //   a: 1,
    //   b: 'test'
    // }
    // func(test)
    // console.log(test)
    // 修改数组
    // const arr = ['1', '2', '3', null]
    // const func = dll.func('void TestArrayFunction(_Inout_ char** arr, int size)')
    // func(arr, arr.length - 1)
  }

  const InitDeviceInfo = () => {
    deviceInfo.list = []
    deviceInfo.count = GetDeviceCount()
    deviceInfo.selectedIdx = Math.min(deviceInfo.selectedIdx, Math.max(deviceInfo.count - 1, 0))

    for (let i = 0; i < deviceInfo.count; i++) {
      const output: string | null = GetDeviceName(i)

      if (!output) {
        deviceInfo.list.push(`Device ${i}`)
        continue
      }

      const match = output.match(/\(([^)]+)\)/)
      if (match) {
        deviceInfo.list.push(match[1])
      } else {
        deviceInfo.list.push(output)
      }
    }
  }

  return {
    deviceInfo,
    InitDeviceInfo,

    getCoreLaunched,
    setCoreLaunched,
    Debug,

    StartCore,
    RestartCore,
    GetDeviceCount,
    SelectDevice,
    GetPeakValue,
    PressKey
  }
}
