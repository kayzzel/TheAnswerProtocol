# Git Practices

How the team works with git in this repository. Applies to every member.

## Branch model

```
main   ── stable, protected ── only receives PRs from dev
dev    ── integration, protected ── receives PRs from feature branches
feats/…── short-lived work branches, one per unit of work
```

`main` must always build and run. Work happens on short-lived branches cut
from `dev`, merged back via pull request, then deleted.

## Branch naming

`<type>/<kebab-case-name>` — enforced by CI on every push and pull request.

| Type         | Use for                                 | Merged?     |
|--------------|-----------------------------------------|-------------|
| `feats/`     | New feature or command                  | yes → dev   |
| `fix/`       | Bug fix                                 | yes → dev   |
| `refactor/`  | No behavior change                      | yes → dev   |
| `docs/`      | Documentation only                      | yes → dev   |
| `ci/`        | Build tool, workflows, linting         | yes → dev   |
| `exp/`       | Experiments and spikes                  | usually no  |
| `other/`     | None of the above                       | case by case|

After the `/`: lowercase kebab-case only — no spaces, underscores, uppercase
or nested slashes. Short and descriptive: `fix/room-exit-validation`, not
`fix/bug`.

Misnamed a branch? Fix it locally and push again:

```sh
git branch -m old-name feats/new-name
git push origin --delete old-name
git push -u origin feats/new-name
```

## Commit messages

[Conventional commits](https://www.conventionalcommits.org/): one commit =
one logical change, subject in the imperative mood.

```
<type>(<optional scope>): <short lowercase summary>
```

Types: `feat`, `fix`, `docs`, `refactor`, `test`, `chore`, `ci`.

```
feat: added take and drop commands to the dispatcher
fix(server): crash on malformed move command
```

Never rewrite commits already on `main` or `dev`. On your own branch it is
fine — push with `--force-with-lease`, never `--force`.

## Pull request flow

1. `git switch dev && git pull && git switch -c feats/my-feature`
2. Work, commit, push.
3. Open a PR targeting `dev` (PRs to `main` only come from `dev`).
4. CI must pass: `lint` (same as `make lint`) and `check-branch-name`.
5. One teammate reviews and approves, merge, delete the branch.

Keep PRs small (easy to review), rebase when `dev` moves under you, and
prefer fixing forward with new commits over re-squashing a whole PR.

## Keeping a branch up to date (rebase)

```sh
git switch feats/my-feature
git fetch origin
git rebase origin/dev
```

Rebase, don't merge the base into your branch: history stays linear,
conflicts are resolved commit by commit, and the PR shows only your changes.

Conflicts — git stops at the first conflicting commit:

```sh
git add <resolved-files> && git rebase --continue   # or: git rebase --abort
```

After a rebase, push with `--force-with-lease`: it refuses to overwrite
commits someone else pushed in the meantime.

Rebase targets:

- `dev` — the normal case.
- `main` — rare; only if the branch was cut from `main`.
- A teammate's unmerged branch — when your work is stacked on it:
  `git rebase origin/feats/their-work`; once it merges, move yours with
  `git rebase --onto origin/dev origin/feats/their-work feats/my-feature`.

Rules: rebase only your own unmerged branches — never `main`, `dev`, or a
branch someone else works on. Keep branches short-lived: the longer a branch
lives, the more painful every rebase. Use `git pull --rebase` (or set
`git config pull.rebase true`) so local `dev` stays linear too.

## What is enforced, and where

| Rule                                | Mechanism                                 |
|-------------------------------------|-------------------------------------------|
| Branch names follow `<type>/<name>` | `check-branch-name` in `branch-name.yml`  |
| Lint (rustfmt + clippy) passes      | `lint` in `lint.yml`, runs `make lint`    |
| PRs to `main` only from `dev`       | `restrict-main-pr.yml`                   |

One-time GitHub settings (they cannot live in repo files):

1. Branch rules for `main` and `dev`: require PR + 1 approval, require
   status checks `check-branch-name` and `lint`, block force pushes.
2. Settings → General → Pull Requests: automatically delete head branches.
3. If a workflow job is renamed, update the required checks too — a missing
   required check blocks all PRs with an endless "Expected — Waiting".

## Small habits

- `target/` and other build output are gitignored — never commit them.
- Branches are cheap: experiment on a new branch rather than growing a
  long-lived one.
