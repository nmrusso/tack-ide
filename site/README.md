# Site

The Tack IDE page, served by GitHub Pages at `https://nmrusso.github.io/tack-ide/` (repository
`https://github.com/nmrusso/tack-ide`). A plain static page: `index.html` + `style.css`, no build
step, no external fonts, scripts or trackers. Open `index.html` in a browser to preview it.

- **Download link**: the `RELEASES_URL` constant at the top of `index.html` (in `<head>`). While it
  starts with `#`, every "Download" button shows "coming soon"; set it to the releases page
  (`https://github.com/nmrusso/tack-ide/releases/latest`) and the buttons point there. The release
  files are `tack-ide_<version>_amd64.AppImage` and `tack-ide_<version>_amd64.deb`.
- **Media**: `media/`, regenerated with `pnpm capture` at the repo root. `media/SHOTS.md` lists every
  file, what it shows and how it is made. The page uses the WebM/MP4 recordings and the WebP stills;
  the PNGs and GIFs are there for READMEs and posts.
- **Hero**: `media/hero-loop.*`, the demo's live scene (`demo.html?scene=live`): four sessions working
  at once, recorded at 1.5× and faded at both ends so it loops; `hero-loop.webp` is its poster.
- **Motion**: recordings play only while on screen, never when the system asks for reduced motion
  (they keep their poster and controls), and without JavaScript they show controls. On wide screens
  the tour keeps the current step's recording in a sticky stage beside the steps.
- Everything shown is a sample project with invented names; see `apps/desktop/ui/demo/`.
