import { copyFileSync, existsSync, mkdirSync } from 'node:fs'
import { resolve } from 'node:path'

const profile = process.argv[2] === 'debug' ? 'debug' : 'release'
const source = resolve('dll', 'target', profile, 'export.dll')
const targetDir = resolve('resources')
const target = resolve(targetDir, 'export.dll')

if (!existsSync(source)) {
  console.error(`[build:dll] Missing compiled DLL: ${source}`)
  process.exit(1)
}

mkdirSync(targetDir, { recursive: true })
copyFileSync(source, target)

console.log(`[build:dll] Synced ${source} -> ${target}`)
