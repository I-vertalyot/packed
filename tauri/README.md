# Packed – native app (Tauri 2)

This folder turns the Packed web app into a real app for Windows, macOS, Linux, Android and iPhone.
The screens are the same `index.html` the website uses (copied in at build time by `prepare-web.mjs`),
so every change to the website is in the next app build too. Rust (`src-tauri/`) adds what a browser
can't do on its own inside an app:

- the **save dialog** for PDFs, inventory exports and backups,
- opening **outside links** (Instagram, Buy me a coffee, WhatsApp, e-mail) in the system browser or app,
- no service worker (the files ship inside the app).

`tauri-bridge.js` connects the two; it does nothing on the website.

## Easiest: let GitHub build it

GitHub → **Actions** → **Build Packed app** → **Run workflow**. After about 15–25 minutes:

- **Windows / macOS / Linux installers** are in a draft release on the **Releases** page
  (`.msi`/`.exe`, `.dmg`, `.deb`/`.AppImage`/`.rpm`). Publish the draft when you're happy.
- **Android** test app: open the finished run and download `packed-android-apk`
  (a debug build: install it on your phone to try it; Google Play needs a signed build, see below).

## Build on your own computer

1. Install [Rust](https://rustup.rs), [Node.js](https://nodejs.org) and the
   [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your system.
2. In this folder: `npm install`
3. Try it: `npm run dev` · Installer: `npm run build`

Android needs Android Studio (SDK + NDK): `npm run android:init`, then `npm run android:build`.
iPhone needs a Mac with Xcode: `npm run ios:init`, then `npm run ios:build`.

## For the stores

- **Google Play:** create an upload key, add it to `src-tauri/gen/android` signing settings
  (see [Tauri: Android code signing](https://v2.tauri.app/distribute/sign/android/)), then
  `npx tauri android build --aab` and upload the `.aab` in Play Console.
- **App Store:** on a Mac with an Apple Developer account, `npx tauri ios build --export-method app-store-connect`
  and upload with Xcode or Transporter.

App ID everywhere: `com.ivertalyot.packed` · Version: in `src-tauri/tauri.conf.json`.
