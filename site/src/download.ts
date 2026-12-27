// Full installers: the visitor's platform first, then every platform.
import { said, spoken, word, type Key } from "./text.ts";
import { ICONS } from "./icons.ts";
import { RELEASES, type Installers } from "./release.ts";

export type Platform = "macArm" | "macIntel" | "windows" | "linux" | "linuxArm";
const PLATFORMS: Platform[] = ["macArm", "macIntel", "windows", "linux", "linuxArm"];

const BUTTON: Record<Platform, Key> = { macArm: "forMacArm", macIntel: "forMacIntel", windows: "forWindows", linux: "forLinux", linuxArm: "forLinuxArm" };
const CARD: Record<Platform, Key> = { macArm: "macArm", macIntel: "macIntel", windows: "windows", linux: "linux", linuxArm: "linuxArm" };
const GLYPH: Record<Platform, keyof typeof ICONS> = { macArm: "apple", macIntel: "apple", windows: "windows", linux: "linux", linuxArm: "linux" };
// What Chromium names the chip, by system.
const CHIPS: Record<string, Record<string, Platform>> = { macOS: { x86: "macIntel", arm: "macArm" }, Linux: { x86: "linux", arm: "linuxArm" } };

type Hints = { platform: string; getHighEntropyValues(hints: string[]): Promise<{ architecture?: string }> };

/** The visitor's platform by user agent; Macs guess Apple silicon. */
export function guess(ua = navigator.userAgent): Platform {
  if (/Windows/.test(ua)) return "windows";
  if (/Macintosh|Mac OS X/.test(ua) && !/iPhone|iPad/.test(ua)) return "macArm";
  if (/Linux|X11|CrOS/.test(ua) && !/Android/.test(ua)) return /aarch64|arm64/.test(ua) ? "linuxArm" : "linux";
  return "windows";
}

/** Chromium names the chip; others keep the guess. */
async function chip(): Promise<Platform | null> {
  const hints = (navigator as Navigator & { userAgentData?: Hints }).userAgentData;
  const chips = hints && CHIPS[hints.platform];
  if (!chips) return null;
  const { architecture } = await hints.getHighEntropyValues(["architecture"]);
  return chips[architecture ?? ""] ?? null;
}

/** Where `p` downloads: its installer, else the release page. */
const target = (p: Platform, installers: Installers | null) => installers?.[p] ?? RELEASES;

/** Download block: this platform's button, a note on Linux packages. */
export function downloads(cards: boolean) {
  let platform = guess();
  let installers: Installers | null = null;

  const block = document.createElement("div");
  block.className = "downloads";
  const button = document.createElement("a");
  button.className = "button";
  button.innerHTML = ICONS.download;
  button.firstElementChild!.setAttribute("aria-hidden", "true");
  const label = said("span", BUTTON[platform]);
  button.append(label);
  const whole = said("p", "whole");
  whole.className = "small";

  const distro = document.createElement("p");
  distro.className = "small";
  const releases = document.createElement("a");
  releases.href = RELEASES;
  releases.textContent = "GitHub Releases";
  distro.append(said("span", "distro"), releases, said("span", "distroEnd"));
  block.append(button, whole, distro);

  const links = PLATFORMS.map((p) => {
    const card = document.createElement("a");
    card.className = "card";
    card.dataset.platform = p;
    card.innerHTML = ICONS[GLYPH[p]];
    card.firstElementChild!.setAttribute("aria-hidden", "true");
    card.append(said("span", CARD[p]), said("span", "installer"));
    return card;
  });
  if (cards) {
    const grid = document.createElement("div");
    grid.className = "cards";
    grid.append(...links);
    block.append(grid);
  }

  const point = () => {
    label.dataset.t = BUTTON[platform];
    label.textContent = word(spoken(), BUTTON[platform]);
    button.dataset.platform = platform;
    button.href = target(platform, installers);
    for (const card of links) card.href = target(card.dataset.platform as Platform, installers);
  };
  point();
  void chip().then((p) => {
    if (!p) return;
    platform = p;
    point();
  });

  return {
    block,
    /** Points every link at the newest release's installers. */
    found(next: Installers) {
      installers = next;
      point();
    },
  };
}
