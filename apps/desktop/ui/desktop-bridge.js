/* Tauri bridge for the native ExCodes C Core. This file is inert in a browser preview. */
(function () {
  "use strict";

  var invoke = window.__TAURI__ && window.__TAURI__.core && window.__TAURI__.core.invoke;

  if (typeof invoke === "function") {
    var themeRoot = document.documentElement;
    var dark;
    function syncWindowTheme() {
      var next = themeRoot.dataset.theme === "dark";
      if (next === dark) return;
      dark = next;
      invoke("sync_window_theme", { dark: next }).catch(function (error) {
        console.warn("Could not sync the window theme:", error);
      });
    }
    new MutationObserver(syncWindowTheme).observe(themeRoot, {
      attributes: true,
      attributeFilter: ["data-theme"]
    });
    syncWindowTheme();
  }

  // Native execution bridge. The Rust host starts a bounded child process; it
  // does not execute user source inside the IDE process.
  window.ExCodesDesktop = {
    isNative: typeof invoke === "function",
    runSource: function (path, source) {
      if (typeof invoke !== "function") {
        return Promise.reject(new Error("Нативный запуск доступен в настольном приложении ExCodes."));
      }
      return invoke("run_native", { path: path, source: source });
    }
  };
  var header = document.getElementById("top");
  if (!header || document.getElementById("exNativeBtn")) return;

  var button = document.createElement("button");
  button.id = "exNativeBtn";
  button.className = "tb";
  button.type = "button";
  button.title = "Состояние нативного ядра и диагностика ПК";
  button.textContent = "ПК";
  var runButton = document.getElementById("runBtn");
  header.insertBefore(button, runButton || null);

  var panel = document.createElement("section");
  panel.className = "ex-native-panel";
  panel.hidden = true;
  panel.setAttribute("role", "dialog");
  panel.setAttribute("aria-label", "ExCodes Core и диагностика компьютера");
  panel.innerHTML =
    '<div class="ex-native-head">' +
      '<div><strong>ExCodes Core</strong><small>Нативное ядро · диагностика системы</small></div>' +
      '<span class="ex-native-spacer"></span>' +
      '<button class="ex-native-close" type="button" aria-label="Закрыть">×</button>' +
    '</div>' +
    '<div class="ex-native-state" id="exNativeState" role="status" data-state="idle"><i class="ex-native-led"></i><span>Готово к диагностике</span></div>' +
    '<div class="diagnostic-track" id="exNativeProgress" aria-hidden="true" hidden><span class="diagnostic-cat">🐈</span></div>' +
    '<div class="ex-native-grid">' +
      '<div class="ex-native-metric"><span>Архитектура CPU</span><b id="exNativeArch">—</b></div>' +
      '<div class="ex-native-metric"><span>Версия ядра</span><b id="exNativeVersion">—</b></div>' +
      '<div class="ex-native-metric"><span>Оперативная память</span><b id="exNativeRam">—</b></div>' +
      '<div class="ex-native-metric"><span>Свободное место</span><b id="exNativeDisk">—</b></div>' +
      '<div class="ex-native-metric"><span>Видеопамять</span><b id="exNativeGpu">—</b></div>' +
      '<div class="ex-native-metric"><span>Статус</span><b id="exNativeCore">—</b></div>' +
    '</div>' +
    '<div class="ex-native-path" id="exNativePath">Путь хранилища появится после диагностики</div>' +
    '<div class="ex-native-actions"><button class="ex-native-refresh" id="exNativeRefresh" type="button">Проверить компьютер</button><span class="ex-native-note">Данные считываются локально и не отправляются в сеть.</span></div>';
  document.body.appendChild(panel);

  function byId(id) { return document.getElementById(id); }
  function mb(value) {
    if (typeof value !== "number" || !Number.isFinite(value)) return "—";
    if (value >= 1024) return (value / 1024).toFixed(1) + " ГБ";
    return Math.round(value) + " МБ";
  }
  function state(kind, message) {
    var el = byId("exNativeState");
    el.dataset.state = kind;
    el.lastElementChild.textContent = message;
  }
  function set(id, value) { byId(id).textContent = value; }

  async function refresh() {
    if (typeof invoke !== "function") {
      state("error", "Откройте ExCodes через Tauri");
      set("exNativeCore", "Нет подключения");
      set("exNativePath", "Браузерный предпросмотр не имеет доступа к нативному ядру.");
      return;
    }

    state("loading", "Читаем данные компьютера…");
    byId("exNativeRefresh").disabled = true;
    byId("exNativeProgress").hidden = false;
    try {
      var core = await invoke("core_status");
      var hardware = await invoke("hardware_probe");
      set("exNativeVersion", core.name + " " + core.version);
      set("exNativeCore", core.initialized ? "Инициализировано" : "Не запущено");
      set("exNativeArch", hardware.architecture);
      set("exNativeRam", mb(hardware.ram_available_mb) + " свободно / " + mb(hardware.ram_total_mb));
      set("exNativeDisk", mb(hardware.disk_available_mb));
      set("exNativeGpu", hardware.gpu_vram_known ? mb(hardware.gpu_vram_available_mb) : "Пока неизвестна");
      set("exNativePath", hardware.storage_path);
      state("ok", "Нативное ядро подключено");
    } catch (error) {
      state("error", "Не удалось получить данные ядра");
      set("exNativeCore", "Ошибка");
      set("exNativePath", String(error));
    } finally {
      byId("exNativeProgress").hidden = true;
      byId("exNativeRefresh").disabled = false;
    }
  }

  button.addEventListener("click", function () {
    panel.hidden = !panel.hidden;
    if (!panel.hidden) byId("exNativeRefresh").focus();
  });
  byId("exNativeRefresh").addEventListener("click", refresh);
  panel.querySelector(".ex-native-close").addEventListener("click", function () {
    panel.hidden = true;
  });
  document.addEventListener("keydown", function (event) {
    if (event.key === "Escape") panel.hidden = true;
  });
})();
