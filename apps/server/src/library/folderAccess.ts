import fs from 'node:fs'
import { z } from 'zod'
import type { HostLink } from '../door/hostLink.js'
import { isWithin } from './folders.js'

/** Which folders of the machine this server gets to see. */
export interface FolderAccess {
  /** The folders the owner has opened, or null where nothing holds the server back. */
  openFolders(): string[] | null
  /** Tries again to get at what is in an open folder, after something in it was refused. */
  renew(folder: string): Promise<void>
}

/** Docker decides by what it mounts, and a server started by hand sees what its account does. */
export const unlimitedAccess: FolderAccess = {
  openFolders: () => null,
  renew: async () => {},
}

export function isOpen(access: FolderAccess, folder: string): boolean {
  const open = access.openFolders()
  return open === null || open.some((outer) => isWithin(outer, folder))
}

const AllowedFile = z.object({ folders: z.array(z.string()) })

/**
 * In the Windows app the server runs in a box that keeps every folder from it, apart from those
 * the owner opened in the app. The app writes them down where the server can only read.
 */
export class AppFolderAccess implements FolderAccess {
  constructor(
    private readonly allowedFile: string,
    private readonly host: Pick<HostLink, 'renewFolder'>,
  ) {}

  openFolders(): string[] {
    try {
      return AllowedFile.parse(JSON.parse(fs.readFileSync(this.allowedFile, 'utf8'))).folders
    } catch {
      // Not written before the first folder is opened.
      return []
    }
  }

  async renew(folder: string): Promise<void> {
    const outer = this.openFolders().filter((open) => isWithin(open, folder))
    await Promise.all(outer.map((open) => this.host.renewFolder(open)))
  }
}
