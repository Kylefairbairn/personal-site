Personal portfolio

Build a public portfolio that helps recruiters and hiring managers quickly understand my experience, see examples of my work, and contact me. Keep hosting free.

## Rust architecture

- Use stable Rust and Cargo. Build the site with a small Rust executable that reads Markdown content and renders HTML using Askama templates and pulldown-cmark.
- Make `cargo run --release -- build` generate a complete static site in `dist/`. Document this command in README.md once implemented.
- Keep Rust in src/, templates in templates/, approved portfolio entries in content/, and public assets in static/. Copy only approved assets into dist/. Keep private notes and original resume drafts outside the public repository.
- Use responsive CSS and minimal JavaScript. Core content and navigation must work with JavaScript disabled.
- Keep the site independent of a running backend. Use a mailto link for contact unless a form is requested.

## Hosting

- Target GitHub Pages on GitHub Free. Build with GitHub Actions and publish only dist/ using the official Pages actions. Support both a root URL and a configurable repository subpath for links and assets.
- For optional self-hosting, serve the same dist/ directory with Tailscale Serve for private previews or Tailscale Funnel for public access. Never expose the repository root.
- Document both hosting paths in README.md. Do not publish, enable Funnel, change repository visibility, or incur costs without my approval.

## Content and design

- Lead with my name, role, and a short description of the problems I solve. Make projects, experience, skills, education, resume, and contact easy to find.
- Describe each project through the problem, my contribution, and the outcome. Use only verified facts. Omit missing details from the public build.
- Use a clean, typography-led layout with restrained color and subtle motion. Support light and dark themes, keyboard navigation, visible focus, and reduced motion. Target WCAG 2.2 AA.
- Give each page a meaningful title and description. Use semantic HTML and descriptive alt text.

## Visual direction

- Use [Anduril](https://www.anduril.com/) as a reference for a cinematic, industrial feel. Keep the identity personal and original. Use my own project imagery and avoid copying Anduril's branding, assets, or page layouts.
- Open with a wide photograph or rendering of my work, a bold headline, and a clear link to view projects. If no suitable image is available, let typography carry the opening.
- Pair large sans-serif headings with small monospaced labels for project numbers, dates, and technologies. Use a precise grid, thin dividers, and generous spacing between sections.
- Build the palette around charcoal, off-white, and steel gray. Reserve one accent color for links, focus states, and key actions.
- Give featured projects room for a wide image, a short caption, and a specific outcome. Avoid repetitive card grids, decorative crosshairs, and fictional technical data.
- Keep transitions subtle. On mobile, preserve the subject of each image and move text below it when an overlay would hurt readability.

## Testing

- Add automated tests alongside new behavior. For bug fixes, add a regression test that reproduces the failure before applying the fix.
- Put Rust unit tests next to the code they cover. Test Markdown rendering, metadata validation, draft filtering, and URL generation for both root and repository subpath hosting.
- Put integration tests in tests/. Run the site generator against small fixture projects in temporary directories. Never overwrite the working dist/ during tests.
- Verify that valid content produces the expected pages, titles, links, and assets. Check that drafts and private files are absent. Invalid required metadata and duplicate output paths should produce a useful error and a nonzero exit code.
- Check internal links, fragment targets, and asset references in generated HTML. Keep external network checks separate so third-party outages do not block builds.
- Use Playwright against the generated site at desktop and mobile widths. Test navigation, project pages, theme switching, and keyboard access. Verify resume and contact targets when configured without sending email. Confirm core content and navigation work with JavaScript disabled.
- Run axe-core on representative pages in both themes. Manually check focus visibility, image cropping, text contrast over images, and reduced motion after visual changes.

## Continuous integration

- On pull requests and pushes to the default branch, run the Rust checks below, build the site, validate generated links, and run browser and accessibility tests. Fail on broken internal links, failed tests, or serious or critical accessibility violations.
- Require all automated checks to pass before deployment. Publish only the tested artifact from an approved deployment. Never deploy from a pull request.
- Document test dependencies, setup, and exact local commands in README.md as each suite is implemented.

## Verification

- Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, and the release build after Rust changes.
- Test generated links and assets at both root and subpath URLs. Check mobile and desktop layouts, keyboard navigation, resume download, and contact links.
- Inspect dist/ for unintended files before publishing. Report any checks that could not run.