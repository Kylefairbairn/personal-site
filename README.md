# Personal portfolio

This repository contains a small Rust static-site generator for a typography-led portfolio. Content lives in Markdown, templates use Askama, and Markdown is rendered with pulldown-cmark. The generated `dist/` directory is the only deployable output.

## Build locally

Install stable Rust, then run:

```sh
cargo run --release -- build
```

The command recreates `dist/` from `content/`, `templates/`, and approved files in `static/`.

Set `SITE_BASE_URL` when the site is hosted below a repository path, for example `SITE_BASE_URL=/portfolio`. It is empty for a custom domain or a repository named `username.github.io`. `SITE_NAME` and `SITE_ROLE` replace the starter identity text during a build.

## Content

Edit `content/index.md` and replace the sample project in `content/projects/`. Every page requires `title`, `description`, `slug`, and `kind` metadata before the `---` separator. Project entries can also have `date` and comma-separated `tags`. Only verified claims should be added to public content.

## GitHub Pages

The workflow in `.github/workflows/pages.yml` runs formatting, Clippy, tests, and the release build before uploading `dist/`. On pushes to `main`, the official GitHub Pages actions deploy the tested artifact. In repository settings, configure Pages to use GitHub Actions and leave Custom domain blank unless you own a domain. This repository is configured for the project URL `/personal-site/`. This uses GitHub Free hosting; it does not change repository visibility or publish anything from this local checkout.

## Optional private preview

After building, serve only `dist/` with Tailscale:

```sh
tailscale serve --https=443 ./dist
```

For a public Funnel, use `tailscale funnel --https=443 ./dist` only after explicitly deciding to expose the preview. Never serve the repository root.

## Verification

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo run --release -- build
```

Browser and axe-core checks should be added when the project has a Playwright test harness. The current starter has no browser-test dependency, so those checks are reported as not yet available rather than silently claimed as passed.
