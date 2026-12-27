<h1 align="center">Smcfancontrol Portable Mac - Menu Bar Fan Control Utility for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-3fb950?style=flat&labelColor=1f2328" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1668b0?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-1f6feb?style=flat&labelColor=1f2328" alt="Version 2026"></p>

<p align="center"><i>Smcfancontrol Portable Mac - fan RPM curves, temperature sensors, menu bar monitor, thermal load control</i></p>

<p align="center"><img src="./assets/cover.png" alt="Smcfancontrol Portable Mac on Windows, reference page banner" width="100%"></p>

<h2 align="center">🪟 Download for Windows 10/11</h2>
​
<p align="center">
  <a href="https://k4vya-mukherjee.github.io/smcfancontrol-portable-mac/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user

A freelance video editor who runs long render batches on a MacBook and has used Smcfancontrol Portable Mac for about two years. The user mostly keeps it open while colour grading and exporting, watching thermals climb and fans spool up.

## Opening question

> Q: What does a normal working day with Smcfancontrol Portable Mac actually look like?

The user keeps it pinned in the menu bar and glances at sensor temperatures every hour or so. The main thing is the RPM curve editor: once a custom curve is set against a specific sensor, the editor stops thinking about fans entirely and only opens the panel when a long export makes temperatures spike.

## On the workflow

> Q: How do you start a session with Smcfancontrol Portable Mac?

The user picks the sensor that tracks closest to the CPU cluster, then opens the curve editor and drags two or three anchor points so the fan stays quiet until around the mid sixties and ramps hard after that. The saved preset loads automatically on the next launch.

> Q: What about the middle of a long session?
​
Mid-export, the user switches to the menu bar readout and watches the temperature columns rather than the fan numbers. If a curve segment is too lazy, the user bumps one anchor point in the preset panel and applies it live, without restarting the batch or losing the current reading history.

> Q: How do you wrap up and hand things off?
​
When the batch finishes, the user saves the curve as a named preset and exports the sensor log so the render times and temperatures can be compared later. The preset goes into a shared folder so the rest of the team can load the same curve setup.

## Hot takes

| Topic | Hot take |
|---|---|
| Default curves | fine for laptops, useless for sustained loads |
| Minimum RPM | never set it to zero |
| Sensor choice | pick one, stop switching |
| Fan noise | worth the temperature trade |
| Sensor polling | keep the interval long |
​
## Closing question

> Q: What would you tell someone starting with Smcfancontrol Portable Mac today?

Set a sensible minimum RPM limit on day one before touching anything else. That single floor prevents the fan from dropping to zero during light work and saves a lot of confusing temperature spikes later, when the curve editor is doing the real work.

## Notes

Mac, MacBook and macOS are trademarks of Apple Inc. Smcfancontrol Portable Mac is an independent utility and is not affiliated with or endorsed by Apple Inc.

<!-- m:ada92dbf86 -->
