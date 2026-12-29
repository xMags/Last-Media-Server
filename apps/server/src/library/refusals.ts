import type { Dir } from 'node:fs'
import fs from 'node:fs/promises'
import type { FolderAccess } from './folderAccess.js'

/**
 * Gets at files that were moved into an open folder during one scan. Windows leaves a moved file
 * with the permissions of the place it came from, so the server is refused at first.
 */
export class Refusals {
  private readonly renewed = new Set<string>()
  private readonly isLimited: boolean

  constructor(private readonly access: FolderAccess) {
    this.isLimited = access.openFolders() !== null
  }

  /** Whether the file can be read, if need be after having its folder opened again. */
  async canRead(file: string, folder: string): Promise<boolean> {
    if (!this.isLimited) return true
    try {
      await this.afterRenewal(folder, async () => (await fs.open(file, 'r')).close())
      return true
    } catch {
      return false
    }
  }

  openFolder(dir: string, folder: string): Promise<Dir> {
    return this.afterRenewal(folder, () => fs.opendir(dir))
  }

  /** Once per folder and scan, as it goes through all of its files. */
  private async afterRenewal<T>(folder: string, read: () => Promise<T>): Promise<T> {
    try {
      return await read()
    } catch (error) {
      if (!this.isLimited || !isRefusal(error) || this.renewed.has(folder)) throw error
      this.renewed.add(folder)
      await this.access.renew(folder)
      return read()
    }
  }
}

function isRefusal(error: unknown): boolean {
  const { code } = error as NodeJS.ErrnoException
  return code === 'EPERM' || code === 'EACCES'
}
