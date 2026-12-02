// Progressive enhancement for the site: theme toggle, before/after slider and the download links.
// Without JavaScript the page still works: the download buttons point to the releases page.
// Loaded as a module (type="module" in layout.ts); the logic that can be tested without a browser is in platform.js.
import { detectPlatform, downloadEntries, PLATFORM_NAMES, KIND_PATTERNS } from "./platform.js";

(function () {
  // ---- Theme toggle -------------------------------------------------------------------------------------------
  function currentTheme() {
    return document.documentElement.getAttribute("data-theme") === "light" ? "light" : "dark";
  }
  function applyTheme(theme) {
    if (theme === "light") document.documentElement.setAttribute("data-theme", "light");
    else document.documentElement.removeAttribute("data-theme");
  }
  function initTheme() {
    var button = document.querySelector("[data-theme-toggle]");
    if (!button) return;
    button.addEventListener("click", function () {
      var next = currentTheme() === "light" ? "dark" : "light";
      applyTheme(next);
      try {
        localStorage.setItem("theme", next);
      } catch (e) {
        /* storage blocked: the choice just lasts for this page */
      }
    });
    // Follow the system as long as the visitor has not chosen.
    var query = window.matchMedia("(prefers-color-scheme: light)");
    query.addEventListener("change", function (event) {
      var stored = null;
      try {
        stored = localStorage.getItem("theme");
      } catch (e) {
        /* ignore */
      }
      if (!stored) applyTheme(event.matches ? "light" : "dark");
    });
  }

  // ---- Before/after slider ------------------------------------------------------------------------------------
  function initCompare() {
    var box = document.querySelector("[data-compare]");
    if (!box) return;
    var range = box.querySelector(".compare-range");
    function update() {
      box.style.setProperty("--pos", range.value + "%");
    }
    range.addEventListener("input", update);
    update();
  }

  // ---- Downloads ----------------------------------------------------------------------------------------------
  function fetchLatestRelease(repo) {
    var key = "latest-release:" + repo;
    try {
      var cached = JSON.parse(sessionStorage.getItem(key) || "null");
      if (cached && Date.now() - cached.time < 10 * 60 * 1000) return Promise.resolve(cached.release);
    } catch (e) {
      /* no cache */
    }
    return fetch("https://api.github.com/repos/" + repo + "/releases/latest", {
      headers: { Accept: "application/vnd.github+json" },
    }).then(function (response) {
      if (!response.ok) throw new Error("GitHub answered " + response.status);
      return response.json().then(function (release) {
        try {
          sessionStorage.setItem(key, JSON.stringify({ time: Date.now(), release: release }));
        } catch (e) {
          /* no cache */
        }
        return release;
      });
    });
  }

  function fillButtons(release) {
    var assets = release.assets || [];
    Object.keys(KIND_PATTERNS).forEach(function (kind) {
      var holder = document.querySelector('[data-kind="' + kind + '"]');
      if (!holder) return;
      var entries = downloadEntries(assets, kind);
      if (entries.length === 0) return; // keep the fallback link to the releases page
      var primary = holder.querySelector(".btn").classList.contains("primary");
      holder.textContent = "";
      entries.forEach(function (entry) {
        var link = document.createElement("a");
        link.className = "btn" + (primary ? " primary" : "");
        link.href = entry.href;
        link.textContent = entry.label;
        var file = document.createElement("span");
        file.className = "file";
        file.textContent = entry.file;
        var wrap = document.createElement("div");
        wrap.appendChild(link);
        wrap.appendChild(file);
        holder.appendChild(wrap);
      });
    });
    var info = document.querySelector("[data-release]");
    if (info) {
      var version = String(release.tag_name || "").replace(/^v/, "");
      var date = release.published_at ? new Date(release.published_at).toLocaleDateString("en", { year: "numeric", month: "long", day: "numeric" }) : "";
      info.textContent = "";
      info.appendChild(document.createTextNode("Latest version " + version + (date ? ", released " + date : "") + ". "));
      var notes = document.createElement("a");
      notes.href = release.html_url;
      notes.textContent = "Release notes";
      info.appendChild(notes);
      info.appendChild(document.createTextNode("."));
    }
  }

  function initDownloads() {
    var data = navigator.userAgentData;
    var platform = detectPlatform({
      userAgent: navigator.userAgent,
      platform: (data && data.platform) || navigator.platform || "",
      maxTouchPoints: navigator.maxTouchPoints,
    });
    var name = PLATFORM_NAMES[platform];
    if (name) {
      var card = document.querySelector('[data-platform="' + platform + '"]');
      if (card) {
        card.setAttribute("data-recommended", "");
        card.querySelector(".badge").hidden = false;
      }
      var hero = document.querySelector("[data-hero-download]");
      if (hero) hero.textContent = "Download for " + name;
      var hint = document.querySelector("[data-hero-hint]");
      if (hint) hint.textContent = "Free and open source · also available for the other systems";
    } else if (platform === "mobile") {
      var mobileHint = document.querySelector("[data-hero-hint]");
      if (mobileHint) mobileHint.textContent = "Siderea Planets is a desktop app. Download it on your Mac, Windows or Linux computer.";
    }

    var repo = document.body.getAttribute("data-repo");
    if (!repo || !window.fetch) return;
    fetchLatestRelease(repo)
      .then(fillButtons)
      .catch(function () {
        var info = document.querySelector("[data-release]");
        if (info) info.textContent = "The newest version could not be looked up. The buttons lead to the releases page.";
      });
  }

  initTheme();
  initCompare();
  initDownloads();
})();
