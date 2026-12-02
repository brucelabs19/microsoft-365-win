<h1 align="center">Microsoft 365 - Office Productivity Suite for Windows 10/11</h1>

<p align="center"><i>A subscription bundle from Microsoft covering Word, Excel, PowerPoint, Outlook, OneDrive and Teams on Windows desktop. The Windows client installs the full desktop applications alongside the OneDrive sync engine and Teams client, all tied to a Microsoft account. Features and availability differ across the Home, Personal, Business and Enterprise tiers.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-44cc11?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3178c6?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-6366f1?style=flat" alt="Release 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Microsoft 365 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://brucelabs19.github.io/microsoft-365-win/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Overview

Microsoft 365 is a subscription service that bundles the desktop Office applications with cloud storage, email, and collaboration tools. On Windows 10 and 11 the installer provisions Word, Excel, PowerPoint, Outlook, Access (Business and Enterprise tiers), Publisher (Business and Enterprise tiers), OneDrive and the Teams desktop client into the local user profile. Documents save to local disk or OneDrive, and Outlook connects to Exchange, IMAP or POP mailboxes.

The build integrates with the Windows shell through OneDrive's Explorer namespace extension, which surfaces cloud files as regular drive letters and adds status icons, right-click sharing and on-demand file hydration. Outlook registers as the default mail and calendar handler, and Teams registers a protocol handler for meeting links. Users choose their storage location, default save targets and sync scope. The installer pre-configures application defaults, update channels, telemetry settings and the OneDrive Known Folder Move behavior.

## Capabilities

* Installs the Word, Excel, PowerPoint and Outlook desktop binaries under `C:\Program Files\Microsoft Office` and registers their COM automation interfaces.
* Runs the OneDrive sync engine as a per-user process that maps cloud storage into File Explorer with status overlay icons and files-on-demand placeholders.
* Registers Outlook as the default handler for `mailto:` links and the Windows Calendar provider, exposing Exchange, IMAP and POP accounts in the system tray.
* Adds a Teams protocol handler so meeting join links open the desktop client rather than the browser.
* Exposes Office document editing through the Windows shell preview pane and thumbnail handlers for `.docx`, `.xlsx` and `.pptx` files.
* Provides a Microsoft AutoUpdate service that polls the configured update channel and applies patches to installed applications.
* Writes diagnostic and telemetry logs to per-user and per-machine directories under `%LOCALAPPDATA%` and `%PROGRAMDATA%`.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 version 1809 | Windows 11 22H2 or later |
| CPU | 1.6 GHz dual-core, SSE2 | 2.0 GHz quad-core |
| RAM | 4 GB | 8 GB or more |
| GPU | DirectX 9 with WDDM 2.0 | DirectX 12 capable |
| Storage | 4 GB free | 8 GB free on SSD |
| Account | Microsoft account or work/school account | Microsoft 365 subscription active |

## Edition Comparison

| Edition | Desktop apps | OneDrive storage | Outlook | Teams | Best for |
|---|---|---|---|---|---|
| Personal | Word, Excel, PowerPoint, Outlook | 1 TB | Included | Free tier only | Single home user |
| Family | Word, Excel, PowerPoint, Outlook | 1 TB per user, up to 6 | Included | Free tier only | Households with multiple users |
| Business Standard | Full suite plus Access, Publisher | 1 TB per user | Included | Full client with scheduling | Small teams needing hosted email |
| Business Premium | Full suite plus Access, Publisher | 1 TB per user | Included | Full client with scheduling | Teams needing device and app management |
| Enterprise E3 | Full suite plus Access, Publisher | 1 TB per user, unlimited archive | Included | Full client with scheduling | Organisations with compliance requirements |

Pick Personal or Family for individual document work without hosted mail. Pick Business Standard or Premium when Exchange-hosted mailboxes and Teams scheduling are needed. Pick Enterprise E3 when retention policies, eDiscovery or advanced compliance controls are required.

## Configuration Reference

Configuration, cache and log locations the Windows client writes to during normal operation.

| Path | Purpose |
|---|---|
| `%LOCALAPPDATA%\Microsoft\Office\` | Per-user Office application settings, recent files and licence cache |
| `%APPDATA%\Microsoft\Templates\` | User document templates for Word, Excel and PowerPoint |
| `%LOCALAPPDATA%\Microsoft\OneDrive\logs\` | OneDrive sync engine logs and telemetry |
| `%APPDATA%\Microsoft\Teams\` | Teams desktop client cache, logs and per-user settings |
| `%PROGRAMDATA%\Microsoft\ClickToRun\` | Click-to-Run installer state and update channel configuration |
| `%LOCALAPPDATA%\Microsoft\Outlook\` | Outlook profile data, OST and PST cache files |

## Everyday Usage

* Open the OneDrive tray icon and pick Settings to change the folders synced to the local machine.
* Right-click a file in File Explorer and select Share to generate a OneDrive link with view or edit permissions.
* Launch Outlook and use the Account Settings dialog to add an Exchange, IMAP or POP mailbox.
* Open the Teams client and select the calendar tab to join a scheduled meeting or start an ad hoc call.

## FAQ

### Can I use Microsoft 365 desktop apps offline?

Yes. The desktop applications run without an internet connection once installed, and OneDrive files marked as available offline remain readable. Licence revalidation occurs periodically when the machine reconnects, and the subscription must be active within the grace period.

### How does OneDrive files-on-demand affect disk usage?

Files on demand keeps cloud-only files as placeholders that take negligible local space. Opening a placeholder downloads the full file transparently. Right-clicking a file and choosing "Always keep on this device" pins it locally, and choosing "Free up space" reverts it to a placeholder.

### What happens to my documents if the subscription lapses?

The desktop applications enter reduced-functionality mode, which allows viewing and printing but blocks editing and creating new documents. OneDrive storage above the free 5 GB tier becomes read-only. Files remain in the cloud and are restored once the subscription is renewed.

### Can I install the desktop apps on multiple machines with one licence?

Personal and Family plans allow installation on a set number of devices tied to the subscribing Microsoft account, managed through the Services and subscriptions page. Business and Enterprise plans assign licences per user and typically permit installation on up to five devices per user.

## Notes

Microsoft 365, Office, OneDrive, Outlook and Teams are trademarks of Microsoft Corporation. This page is an independent reference describing the Windows desktop client and is not affiliated with or endorsed by Microsoft.