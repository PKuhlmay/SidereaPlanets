import { createApp } from "vue";
import App from "./App.vue";
import HelpApp from "./HelpApp.vue";
import SettingsApp from "./SettingsApp.vue";
import "./align";
import { initCpus } from "./compute";
import { startDerotation } from "./derotation";
import { initLanguage } from "./i18n";
import { listenForLanguage, startBackendLanguage } from "./i18n/native";
import { HELP_QUERY } from "./helpWindow";
import { SETTINGS_QUERY } from "./settingsWindow";
import { handleContextMenu, handleHelpShortcut } from "./shortcuts";
import { isFirstWindow } from "./windowEvents";
import { startAdvancedControlsStore } from "./advancedControls";
import { startPreviewAreaStore } from "./previewArea";
import { startSidereaStore } from "./siderea";
import { isMac } from "./logic/platform";
import { restoreTheme } from "./theme";
import "../../docs/design/tokens.css";
import "./app-tokens.css";
import "./styles.css";

restoreTheme();
// The language of the interface: the remembered choice, else the one of the system (i18n/index.ts). Every window follows a choice made in another.
initLanguage();
void listenForLanguage();
// The Mac look of focus rings, steppers and sliders (styles.css, NumberField.vue) hangs on this class.
if (isMac) document.documentElement.classList.add("mac");
// The help window loads the same page with ?view=help and shows only the documentation; the Settings window of the Mac loads it with
// ?view=settings. Neither is the work view: they start none of what the main window starts below.
const query = new URLSearchParams(location.search).toString();
const helpWindow = query === HELP_QUERY;
const settingsWindow = query === SETTINGS_QUERY;
const mainWindow = !helpWindow && !settingsWindow;
createApp(helpWindow ? HelpApp : settingsWindow ? SettingsApp : App).mount("#app");

// Release builds: no native context menu except in text fields. Reload keys are blocked in shortcuts.ts, in the main window by
// handleShortcut (App.vue) and in the help window here.
document.addEventListener("contextmenu", handleContextMenu);
if (!mainWindow) window.addEventListener("keydown", handleHelpShortcut);

// The menu bar and the file dialogs of the backend speak the language of the window.
if (mainWindow) startBackendLanguage();
// Settings > Preview Area comes back as it was left.
if (mainWindow) startPreviewAreaStore();
// Show Advanced Controls is one setting for all windows: it comes back as it was left and follows the other windows.
if (mainWindow) startAdvancedControlsStore();
// Send to Siderea in the Save step comes back as it was left.
if (mainWindow) startSidereaStore();
// The CPUs field needs the number of cores from the backend.
if (mainWindow) void initCpus();
// De-rotate images asks the core for span, rotation and disc whenever its settings or the kept frames change.
if (mainWindow) startDerotation();

// PLANETS_PREVIEW_BENCH in the environment of the app starts the measurement of the live preview (previewBench.ts).
if (mainWindow && "__TAURI_INTERNALS__" in window && isFirstWindow()) void import("./previewBench").then((m) => m.runPreviewBench());

// Dev builds can jump into any state of the window without a recording (see preview.ts); release builds drop this.
if (import.meta.env.DEV && mainWindow) void import("./preview").then((m) => m.applyPreview(location.search));
