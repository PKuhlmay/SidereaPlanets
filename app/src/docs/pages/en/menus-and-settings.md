---
title: Menus and settings
group: Using the window
order: 8
---
# Menus and settings

A menu closes with Escape or a click outside. An entry with an arrow opens a submenu to its right.

## Recent Recordings

The recordings you opened last, newest first (up to ten). A click opens the file again. In the menu bar of the Mac (**File ▸ Open Recent**) every entry names the folder after the file name, for example *JUPITER.SER — /Users/me/Astro/2026-11-27*, because a native menu cannot show a tooltip; a long folder is shortened in the middle. In the toolbar menu the folder is in the tooltip. When there are none yet, the menu says *No recent recordings*. The list is kept between runs. **Clear Recent** at the end of the menu (and under the list in the step *Open*) empties it; the files themselves stay where they are, and the recording that is open stays open. To drop a single entry, click the **×** at its end or right-click it and choose **Remove from list**; the file stays where it is and nothing is opened.

## Settings

On Windows and Linux the toolbar has a **Settings** menu with the entries below (**Ctrl+,** opens it). On the Mac there is no such menu: **Siderea Planets ▸ Settings… (⌘,)** opens a **Settings window** of its own with **CPUs**, **Preview Area**, **Language**, **Red Light**, **Show Advanced Controls**, **Show CPU and Memory Usage** and **Check for updates automatically**; a change takes effect at once and is kept as described below. Escape closes the window.

| Entry | Choices | Default |
|---|---|---|
| Preview Area | 2048 × 2048 px · 1024 × 1024 px · 512 × 512 px · 256 × 256 px · 128 × 128 px | 512 × 512 px; the size you choose is kept between runs |
| Theme | Dark · Light · Red Light. On the Mac the window follows macOS, and *Red Light* is a check box in the Settings window | Dark; your choice is kept between runs |
| Language | English · Deutsch · Français · Italiano · Español, each in its own name; see *Language* below | the language of the computer if the app has it, else English; your choice is kept between runs |
| Show Advanced Controls | check box: opens the *Advanced* section of every step panel when you tick it. You can close and open each section on its own afterwards; unticking leaves them as they are | off; your choice is kept between runs |
| Show CPU and Memory Usage | check box: the CPU load of the app as a share of all cores and the memory it holds, at the left end of the status bar. It is measured once a second while the window is visible; unticked, the field goes and nothing is measured | on |
| Check for updates automatically | check box: look for a new version when the app starts, at most once a day, see [Updates](updates) | on |
| Check for Updates… | (Windows and Linux; on the Mac it is in the menu *Siderea Planets*) looks for a new version at once | |

**Red Light** is for the night at the telescope: the whole window turns red on black, so that your eyes stay adapted to the dark. The image itself keeps its colors, because you judge sharpness and color on it; a bright planet still shines. Lines in a graph that differ only by color otherwise are told apart by dashes in red light.

Below them, under *Not available yet*, the menu lists dimmed entries that no step uses yet: Automatic Processing, Autodetect Color/BW, Luminance Setting, Stretch FIT/TIFF, Play Sounds, Swap Red/Blue Channel, Wait When Loading a Single Image, Maximize During Messages, Save to Subdir and Bias Subtract. The check boxes that switch things on the image on and off are not in a menu of the toolbar but in **Show ▾** at the top right of the image, see [The image area](image-area). The **Preview Area** is the part of the image that the wavelet preview calculates, see [Wavelet sharpening](wavelet-sharpening).

## Language

The window, its menus, the status messages, the dialogs and this documentation are available in **English**, **Deutsch**, **Français**, **Italiano** and **Español**. At the first start the app uses the language of the computer, or English when it does not have that one. **Settings ▸ Language** changes it; every language is listed under its own name, so you can find it even when the window is in a language you do not read. The change applies at once, without a restart, in the main window, the Settings window, this Help and, on the Mac, the menu bar, and is kept for the next start.

- The Help shows the pages in the language you chose. A page that is not translated yet is shown in English.
- English is the source language; German is written by hand. **French, Italian and Spanish are machine translations** and can contain mistakes: the About dialog says so when one of them is on. Corrections are welcome, see the section *Translations* of CONTRIBUTING.md in the source code.
- Technical terms of astrophotography keep their English name where that is what you meet in other programs and forums: Alignpoints, Align, Stack, Wavelets, Frames, Preview Area, Darkframe and Flatfield. The [Glossary](glossary) names both forms, the English and the local one.
- Numbers, sizes and dates follow the language: German has a decimal comma (*0,50*), English a point (*0.50*). In a number field you can type either a point or a comma.
- Texts that come from the computing engine itself, such as the technical detail of a file error, and the list of third-party licenses stay in English.

## Toolbar

**Select Recording…** opens a recording, like the button in the step *Open*; you can also drop a video or images onto the window. **New Project** next to the menus clears the window back to the start (see *File* below); it is locked while a calculation runs and until a recording is open. **New Window** opens another window with a project of its own (see *Several windows*); it is always available. **Open Project…** and **Save Project…** next to the menus open and save a project file (see [Save and export](save-and-export)). **Open Project…** is locked while a calculation runs; **Save Project…** is also locked until a recording is open. The field **CPUs** (CPU cores to use; on the Mac it is in the Settings window instead of the toolbar) is the number of threads that all calculations use: Set Alignpoints, Align, Stack, Save Aligned Video and Save Averaged Video, the wavelet preview and Do All, the color and tone panels and saving an image. It starts at the number of logical cores of your computer and goes from 1 up to that number; a smaller or larger value is set to the nearest one. So all cores are used from the start; lower the number if the computer should stay free for other work. A change applies to the next calculation, a running one finishes with the number it started with. The value is not saved in the project file, because the number of cores belongs to the computer. **About** shows the version of Siderea Planets, its license (GPL-3.0-or-later) and a link to the source code; **Third-party licenses** in the same dialog lists the licenses of the components the program contains. Escape closes the dialog.

In a narrow window some toolbar buttons show only their icon, so that everything fits; the tooltip still says what the button does, and a screen reader still reads its name. The label of the field **CPUs** goes first, then **About**, **Help**, **Save Project…**, **Open Project…** and **New Project**, and last **Cancel** and **Pause** together. **About** then shows an info circle, **Cancel** a cross and **Pause** a pause symbol (a play symbol while the calculation is paused). In a wider window the labels come back.

## Several windows

**New Window** (**⇧⌘N**, Windows and Linux: **Ctrl+Shift+N**; in the toolbar next to *New Project* and, on the Mac, in the menu *File*) opens another window in the empty start state. Every window is a project of its own: it has its own recording, alignpoints, results, progress, **Cancel** and **Pause**, so you can align one recording while you look at another, and a calculation in one window does not touch the others. The title of a window names the recording or project in it, so you can tell them apart; on the Mac the menu **Window** lists them.

All windows run on the same computer. The number of threads in **CPUs** applies to all of them, so two calculations at the same time share the cores and each takes longer. The settings, the list of *Recent Recordings*, the schemes, the theme and the language are the same in all windows; a change in one shows in the others at once.

On the Mac the menu bar and the shortcuts act on the window you worked in last. A file that is opened from outside (a double-click in the Finder, **Open With**, a second start on Windows and Linux) opens in that window when it has no recording yet, and in a new window otherwise.

Closing a window ends its project: the recording and the results are dropped, the memory is freed and a calculation that is still running in it is stopped. If the window holds a result that is not saved you are asked first (see [Save and export](save-and-export)). **Quit Siderea Planets** (**⌘Q**) asks in every window that holds such a result, one after the other, and brings that window to the front each time; **Cancel** in any of them stops the quit, and so does closing the window that is asking. On Windows and Linux there is no Quit: closing the last window ends the app.

## On the Mac

The Mac has a menu bar as well as the toolbar; every item does what the same button of the window does and is dimmed when the button is locked.

- **Siderea Planets ▸ About Siderea Planets** opens the same About dialog as the toolbar (version, license, source code). **Check for Updates…** looks for a new version, see [Updates](updates). **Settings… (⌘,)** opens the Settings window (see *Settings* above). **Quit Siderea Planets (⌘Q)** asks first when a result is not saved (see [Save and export](save-and-export)). The theme follows the appearance of macOS, light or dark, also while the app runs, so there is no *Theme* entry; *Red Light* in the Settings window switches to red light and back. The Mac toolbar has neither the *Settings* menu nor the field *CPUs*; both are in the Settings window.
- **File** has **New Project (⌘N)**, which clears the window back to the start: the recording, the alignpoints, the stack and every other result are closed, and the step *Open* is shown again. Your settings, the schemes and *Recent Recordings* stay as they are. It is dimmed while a calculation runs and while no recording is open, and when the stack or the sharpened image is not saved you are asked first (see [Save and export](save-and-export)). The menu also has **New Window (⇧⌘N)** (see *Several windows*), **Select Recording… (⌘O)**, **Open Recent** (the list of *Recent Recordings*, with the folder of each file; it is dimmed while a calculation runs, and **Clear Menu** at its end empties it), **Open Project…**, **Save Image… (⌘S)** and **Save Project…**. **Save Image…** writes the stacked or sharpened image in the file type chosen last (*TIFF (16 bit)* at the start), without asking for the type again; it is dimmed until the stack exists.
- **Edit** has Undo, Redo, Cut, Copy, Paste and Select All for the number and text fields.
- **View** has **Zoom In (⌘+)**, **Zoom Out (⌘-)**, **Zoom to Fit (⌘0)** and **Actual Size (⌘1)** for the image; **Previous Frame (⌥⌘←)** and **Next Frame (⌥⌘→)**, which work in the steps with the frame bar; **Show Image**, the check marks of the **Show ▾** menu at the top right of the image (see [The image area](image-area)) for the step you are on, so that you can switch them without the mouse; and full screen. *Show Image* says *Nothing to Show* until a recording is open and the step is not *Open*.
- **Run** has **Cancel (⌘.)**, **Pause (⌘P)** (it reads **Resume** while paused) and **Go to Step** with the seven steps, named as in the step bar (*Open*, *Alignpoints*, *Align*, *Best Frames*, *Stack*, *Wavelets*, *Save*; ⌥⌘1 to ⌥⌘7), which open a step like a click on the step bar.
- **Window** has Minimize and Zoom, then lists the open windows with their titles; choosing one brings it to the front. **Help ▸ Siderea Planets Help (⇧⌘H)** opens this documentation.

Double-clicking a project file (`.sidereaplanets`) in Finder, or choosing **Open With ▸ Siderea Planets**, opens the project. **Open With** and a drop on the Dock icon (or on the app in Finder) also work for recordings: SER and AVI videos, FITS frames and still frames (BMP, JPEG, TIFF, PNG). Several image files dropped together open as one series. Siderea Planets is the default app for SER files only; for the other types it is offered under **Open With** and does not replace the program you have chosen. On Windows and Linux a double-click on a project file in the file manager does the same, once the app is installed with its installer or package; if Siderea Planets is already running, the project opens in the window you worked in last when that is empty, and in a new window otherwise. Dropping a recording or a project file on the window opens it too.

## Keyboard shortcuts

The shortcuts use **⌘ (Cmd)** on the Mac and **Ctrl** on Windows and Linux. The step shortcuts differ because Alt and a digit is free on Windows only.

| What | Mac | Windows and Linux |
|---|---|---|
| New Project | ⌘N | Ctrl+N |
| New Window | ⇧⌘N | Ctrl+Shift+N |
| Select Recording… | ⌘O | Ctrl+O |
| Save Image… (in the file type chosen last) | ⌘S | Ctrl+S |
| Settings menu | ⌘, | Ctrl+, |
| Cancel a calculation | ⌘. | Ctrl+. |
| Pause or resume a calculation | ⌘P | Ctrl+P |
| Open step 1 to 7 | ⌥⌘1 to ⌥⌘7 | Alt+1 to Alt+7 |
| Previous and next frame | ← → or ⌥⌘← and ⌥⌘→ or ⌘[ and ⌘] | ← → or Ctrl+[ and Ctrl+] |
| Open this Help | ⇧⌘H | F1 |
| Zoom in, zoom out | ⌘+ and ⌘- | Ctrl+plus and Ctrl+minus |
| Fit the image, show it at 100% | ⌘0 and ⌘1 | Ctrl+0 and Ctrl+1 |

A shortcut that does not fit the moment does nothing: during a calculation only Cancel works, and the arrow keys leave a text or number field to its cursor. The bracket keys are found by their place on the keyboard, so they work with a German keyboard too (the keys right of the letter P). There the second one is the plus key, which zooms in, so use → for the next frame; ⌘ü still goes back. The menu names **⌥⌘←** and **⌥⌘→** for Previous and Next Frame because ⌘[ would be ⌥⌘5 on a German keyboard, the shortcut of step 5; the arrow keys are in the same place on every keyboard. Help sits on a letter and on F1 so that it is the same key on a US and on a German keyboard (the usual ⇧⌘/ would be ⇧⌘ß there).

## Number fields

Click in a field and type, or use the small arrows or the up and down keys. Type the decimal separator as a point or as a comma; the field shows it the way your language writes it (a comma in German, French, Italian and Spanish). Denoise shows two decimals, Sharpen three.
