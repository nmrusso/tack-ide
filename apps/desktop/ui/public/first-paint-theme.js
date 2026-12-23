// Runs while the page's head is read, before anything is painted (a module would run after): takes the
// `dark` class off <html> when the saved theme is Light, or System on a light system. The app keeps the
// class from then on (`followTheme`); `theme.test.ts` checks both read the preference alike.
// A file and not an inline script: the content security policy allows the app's own files only.
(function () {
  try {
    var saved = JSON.parse(localStorage.getItem("tack-ide.appearance"));
    var theme = saved && saved.version === 1 && saved.value ? saved.value.theme : null;
    var systemIsLight = !window.matchMedia("(prefers-color-scheme: dark)").matches;
    if (theme === "light" || (theme === "system" && systemIsLight)) document.documentElement.classList.remove("dark");
  } catch {
    // Nothing readable was saved: dark, the default, which the page already has.
  }
})();
