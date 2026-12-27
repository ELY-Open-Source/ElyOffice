import { test as base } from "@playwright/test";

export { expect, type Page } from "@playwright/test";

export const VERSION = "9.9.9";
export const DOWNLOADS = 12345;
const DL = `https://github.com/ELY-Open-Source/ElyOffice/releases/download/v${VERSION}`;
export const SOURCES = {
  own: `${DL}/ElyOffice-${VERSION}-c0ffee12-source.tar.gz`,
  upstream: `${DL}/ElyOffice-${VERSION}-c0ffee12-upstream-source.tar.gz`,
};
export const INSTALLERS = {
  macArm: `${DL}/ElyOffice-${VERSION}-arm64.pkg`,
  macIntel: `${DL}/ElyOffice-${VERSION}-x86_64.pkg`,
  windows: `${DL}/ElyOffice-${VERSION}-windows-x86_64-setup.exe`,
  linux: `${DL}/ElyOffice-${VERSION}-linux-x86_64.AppImage`,
  linuxArm: `${DL}/ElyOffice-${VERSION}-linux-aarch64.AppImage`,
};

// Every page reads this version.
export const test = base.extend<{ release: void }>({
  release: [
    async ({ context }, use) => {
      await context.route("**/release.json", (r) => r.fulfill({ json: { version: VERSION, installers: INSTALLERS, sources: SOURCES, downloads: DOWNLOADS } }));
      await use();
    },
    { auto: true },
  ],
});
