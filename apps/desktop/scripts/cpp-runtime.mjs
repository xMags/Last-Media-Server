/**
 * Microsoft's C++ runtime, which a fresh Windows doesn't have. The app and the part of the
 * server that checks passwords don't start without it. Visual Studio brings copies that may be
 * passed on beside a program.
 */
import { execFileSync } from 'node:child_process'
import fs from 'node:fs'
import path from 'node:path'

const FILES = ['vcruntime140.dll', 'vcruntime140_1.dll']

export function needsCppRuntime(program) {
  const names = fs.readFileSync(program).toString('latin1').toLowerCase()
  return FILES.some((file) => names.includes(file))
}

export function addCppRuntime(folder) {
  const source = newestRuntime()
  for (const file of FILES) fs.copyFileSync(path.join(source, file), path.join(folder, file))
}

function newestRuntime() {
  const versions = path.join(visualStudio(), 'VC', 'Redist', 'MSVC')
  const folders = fs
    .globSync('*/x64/Microsoft.VC*.CRT', { cwd: versions })
    .sort((a, b) => a.localeCompare(b, 'en', { numeric: true }))
  const newest = folders.at(-1)
  if (!newest) throw new Error('Visual Studio has no C++ runtime to pass on.')
  return path.join(versions, newest)
}

function visualStudio() {
  const programs = process.env['ProgramFiles(x86)'] ?? 'C:\\Program Files (x86)'
  const finder = path.join(programs, 'Microsoft Visual Studio', 'Installer', 'vswhere.exe')
  const options = ['-latest', '-products', '*', '-property', 'installationPath']
  return execFileSync(finder, options, { encoding: 'utf8' }).trim()
}
