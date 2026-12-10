# Contributing to Rollive

Thanks for helping. Rollive accepts contributions through pull requests from forks.

## Workflow

1. Fork `yanchirino/rollive` and clone your fork.
2. Create a branch from `main` in your fork: `git switch -c fix/short-name`.
3. Make your change and run the checks below.
4. Push to your fork and open a pull request against `main`.

Only maintainers can push branches to this repository. `main` is protected: every change lands
through a reviewed pull request, squash-merged, with CI green on macOS, Windows and Linux. CI on
pull requests from first-time and outside contributors runs after a maintainer approves it.

## Running on macOS

Dev builds are signed with your first Apple Development identity (pick another with
`ROLLIVE_SIGNING_IDENTITY`), so the keychain keeps trusting the app across rebuilds. Without one,
macOS asks for the keychain password for every saved account after each rebuild.

## Before opening a pull request

```sh
pnpm install --frozen-lockfile
pnpm run guardrails
pnpm run lint
pnpm run coverage   # Rust and frontend coverage must stay at or above 85 %
```

## Rules

- One concept per file, feature-per-module layout, everything typed, no magic strings.
- Exact dependency versions only (`=x.y.z` in Cargo, `save-exact` in pnpm).
- Tests live in each crate's `tests/` folder and in `apps/desktop/tests/`, never next to sources.
- Lines up to 100 characters; comments only explain a non-obvious why.
- UI changes need an approved design in the project's Penpot file first; open an issue to discuss.

## Releases and updates

Pushing a `v*` tag runs `.github/workflows/release.yml`: it builds every bundle, creates the GitHub
Release and uploads `latest.json`, the manifest the in-app updater reads. Tags with a `-` (such as
`v1.2.0-beta.1`) are published as prereleases and stay out of the stable channel.

Updates are signed. The app ships with the updater key set to `UNCONFIGURED`, which keeps updates
off, so a maintainer sets them up once:

1. Generate the key pair outside the repository and keep the private key out of it:

   ```sh
   pnpm --dir apps/desktop tauri signer generate -w ~/.tauri/rollive.key
   ```

2. Paste the public key (the contents of `~/.tauri/rollive.key.pub`) as `plugins.updater.pubkey` in
   `apps/desktop/src-tauri/tauri.conf.json` and commit it.
3. Store the private key as the repository secret `TAURI_SIGNING_PRIVATE_KEY`, and its password, if
   it has one, as `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`.

Without the secret, releases still publish installers but no signed updater bundles. Losing the
private key means installed apps can no longer update: back it up somewhere safe.

## Licence

By contributing you agree that your contribution is licensed under GPL-3.0-or-later.
