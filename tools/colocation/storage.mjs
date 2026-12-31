import {existsSync, mkdirSync, realpathSync} from 'node:fs'
import {basename, dirname, isAbsolute, join, relative, resolve, sep} from 'node:path'

export function within(dir, path) {
  const part = relative(dir,path)
  return !isAbsolute(part) && part !== '..' && !part.startsWith('..' + sep)
}

export function freshDestination(path, excluded = []) {
  if (!path) throw new Error('supply a new private directory')
  const target = resolve(path)
  const parent = realpathSync(dirname(target))
  const root = join(parent,basename(target))
  if (existsSync(root) || excluded.some(dir => within(dir,root))) {
    throw new Error('destination must be new and outside existing archives')
  }
  for (let dir = parent; ; dir = dirname(dir)) {
    if (existsSync(join(dir,'.git')) ||
        (existsSync(join(dir,'HEAD')) && existsSync(join(dir,'objects')))) {
      throw new Error('choose private storage outside a Git repository')
    }
    if (dir === dirname(dir)) break
  }
  mkdirSync(root,{mode:0o700})
  return root
}
