// Check a mechanical import before any overlays or builds. The caller
// supplies the trusted Git adapter and real, disjoint worktree paths.
import {parseListing, verifyProjection} from './projection.mjs'

export function verifyCandidate({git, mapping, expectedTree, parents, priorHead}) {
  const value = (...args) => git(...args).trimEnd()
  if (value('rev-parse','--is-shallow-repository') !== 'false') {
    throw new Error('candidate requires full history')
  }
  const head = value('rev-parse','--verify','HEAD^{commit}')
  if (!/^[a-f0-9]{40}$/.test(head) || (priorHead && priorHead !== head)) {
    throw new Error('candidate HEAD changed')
  }
  // Preserve Flow first-parent history and the three independent sources.
  if (parents.length !== 4 || new Set(parents).size !== 4 ||
      value('rev-list','--parents','--max-count=1',head) !== [head,...parents].join(' ')) {
    throw new Error('expected the four reviewed import parents in order')
  }
  const tree = value('rev-parse','--verify',head + '^{tree}')
  if (tree !== expectedTree) throw new Error('candidate tree differs from mechanical import')
  const entries = parseListing(git('ls-tree','--full-tree','-r','-l','-z',head))
  const parity = verifyProjection(mapping, entries)
  const index = git('ls-files','-v','-z').split('\0')
  if (index.pop() !== '' || index.length !== entries.length ||
      index.some(entry => !entry.startsWith('H '))) {
    throw new Error('candidate index incomplete or hiding paths')
  }
  if (git('status','--porcelain=v1','-z','--untracked-files=all','--ignored=matching',
          '--ignore-submodules=none') !== '') {
    throw new Error('candidate needs a clean checkout including ignored files')
  }
  if (value('rev-parse','--verify','HEAD^{commit}') !== head) {
    throw new Error('candidate HEAD changed during verification')
  }
  return {head, tree, parents, parity, adoption_authorized:false}
}
