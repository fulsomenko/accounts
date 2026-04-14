# Changesets

This directory contains changesets — small files describing changes that will be
included in the next release.

## Creating a changeset

```bash
./scripts/create-changeset.sh
```

Or manually create a `.md` file with the following frontmatter:

```markdown
---
bump: patch   # patch | minor | major
---

Brief description of the change.
```

## Bump types

| Type | When to use |
|---|---|
| `patch` | Bug fixes, documentation, internal refactors that don't affect the public API |
| `minor` | New backwards-compatible features or additions to the public API |
| `major` | Breaking changes to the public API |

## Release flow

1. Accumulate changesets on feature branches
2. On merge to `master`: `./scripts/bump-version.sh` reads changesets and bumps crate versions
3. `./scripts/aggregate-changelog.sh` prepends entries to `CHANGELOG.md`
4. `./scripts/publish-crates.sh` publishes all crates in dependency order
