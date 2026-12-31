// OneMacOS FE adaptation of OneLinux-FE's switcher. See Credits.txt.
"use strict";
const $ = selector => document.querySelector(selector);
const stage = $("#stage");
const panel = $("dialog");
const titles = {
  about: "About This Tablet", settings: "System Settings", setup: "macOS Setup",
  recovery: "Return and Recovery", report: "Device Report"
};
const steps = {
  SETUP: ["Check graphics", "Keep FE 7 installed. This updates the shared runtime and tests graphics while One UI stays active. Use one controller at a time. Restore the FE 7 runtime before returning to that app.", "Set up and check GPU"],
  PREPARE: ["Prepare macOS", "Connect to Wi-Fi and leave at least 60 GB free. The download is about 13.7 GB. You can retry if interrupted.", "Download and prepare macOS"],
  CHECK: ["Check readiness", "Check the guest, graphics, battery, volume keys and recovery tools while One UI stays active.", "Run full preflight"],
  BOOT: ["Review before switching", "Read the report and save your work. Finger touch, Wi-Fi, Bluetooth and desktop speed are still unverified. For a first test, boot briefly and hold both volume keys for 3 seconds to return to One UI.", "Switch to macOS…"]
};
let port;
let state = {};
let page;
const stack = [];
const send = action => port?.postMessage(action);

function showSystem(host) {
  stage.classList.toggle("host", host);
  $("#macOS").setAttribute("aria-pressed", String(!host));
  $("#oneUI").setAttribute("aria-pressed", String(host));
  $("h1").textContent = host ? "One UI" : "macOS";
  $("#version").textContent = host ? state.system || "Android" : "27.2.1";
  $("#edition").textContent = host ? "In use" : "Experimental";
  $("#openSystem span").textContent = host ? "Return guide" :
    state.busy ? "View progress" : state.eligible === false ? "Device check" :
    state.step === "BOOT" ? "Review switch" :
    !state.step || state.step === "SETUP" ? "Set up macOS" : "Continue setup";
}
$("#macOS").onclick = () => showSystem(false);
$("#oneUI").onclick = () => showSystem(true);
$("#openSystem").onclick = () => openPage(stage.classList.contains("host") ? "recovery" : "setup");
let start;
stage.addEventListener("pointerdown", e => {
  start = e.isPrimary && !e.target.closest("button,nav,header") ? e : null;
});
stage.addEventListener("pointerup", e => {
  if (start?.pointerId !== e.pointerId) return;
  const dx = e.clientX - start.clientX;
  if (Math.abs(dx) > Math.max(50, Math.abs(e.clientY - start.clientY) * 1.5)) showSystem(dx < 0);
  start = null;
});
document.addEventListener("keydown", e => {
  if (!panel.open && ["ArrowRight", "ArrowLeft"].includes(e.key)) showSystem(e.key === "ArrowRight");
});

function render() {
  const {step, eligible, busy, status} = state;
  const supported = eligible && Object.hasOwn(steps, step);
  const [title, detail, action] = supported ? steps[step] : eligible === false ?
    ["Device unavailable", "Requires SM-X520, gts10fewifi, Exynos 1580 and Vulkan 1.3 or later.", "Device check failed"] :
    ["Connecting to FE", "Open the controller on your tablet to start setup.", "Waiting for Android"];
  $("#stepTitle").textContent = title;
  $("#detail").textContent = detail;
  $("#advance").textContent = busy ? "In progress…" : action;
  $("#advance").disabled = !supported || busy;
  const current = supported ? Object.keys(steps).indexOf(step) : -1;
  document.querySelectorAll("li").forEach((item, index) => {
    item.classList.toggle("done", index < current);
    if (index === current) item.setAttribute("aria-current", "step");
    else item.removeAttribute("aria-current");
  });
  for (const key of ["model", "system", "chip", "gpu", "storage"]) {
    $("#" + key).textContent = state[key] || "—";
  }
  $("#space").textContent = state.storage || "";
  document.querySelectorAll("[data-action]").forEach(button => {
    button.disabled = !port || busy || (!eligible && button.dataset.action !== "copy");
  });
  $("progress").hidden = !busy;
  $("#status").textContent = status || "";
  $("footer").hidden = !busy && !["setup", "report", "recovery"].includes(page);
}

function openPage(name, remember = true) {
  if (panel.open && remember) stack.push(page);
  $("#back").hidden = !stack.length;
  $("#output").textContent = "";
  page = name;
  $("#heading").textContent = titles[name];
  document.querySelectorAll("#pages section").forEach(section => section.hidden = section.id !== name);
  if (name === "report") send("report");
  render();
  if (!panel.open) panel.showModal();
  panel.scrollTop = 0;
  $("#close").focus({preventScroll:true});
}
window.androidBack = () => {
  if (!panel.open) return false;
  if (stack.length) openPage(stack.pop(), false);
  else panel.close();
  return true;
};
panel.addEventListener("cancel", e => { e.preventDefault(); window.androidBack(); });
panel.addEventListener("close", () => { stack.length = 0; $("#output").textContent = ""; });
panel.addEventListener("click", e => {
  if (e.target !== panel) return;
  const rect = panel.getBoundingClientRect();
  if (e.clientX < rect.left || e.clientX > rect.right || e.clientY < rect.top || e.clientY > rect.bottom)
    panel.close();
});
$("#close").onclick = () => panel.close();
$("#back").onclick = window.androidBack;
for (const button of document.querySelectorAll("[data-open]")) {
  button.onclick = () => openPage(button.dataset.open);
}
$("#advance").onclick = () => send("advance:" + state.step);
for (const button of document.querySelectorAll("[data-action]")) {
  button.onclick = () => send(button.dataset.action);
}
for (const id of ["motion", "solid", "wallpaper"]) {
  const field = $("#" + id);
  field.onchange = () => {
    const value = id === "wallpaper" ? field.value : String(field.checked);
    try { localStorage.setItem(id, value); } catch { /* Optional on offline previews. */ }
    if (id === "wallpaper") document.documentElement.dataset.wall = value;
    else document.documentElement.classList.toggle(id === "motion" ? "still" : id, field.checked);
  };
  try {
    const saved = localStorage.getItem(id);
    if (id === "wallpaper" && ["dusk", "night", "wave"].includes(saved)) field.value = saved;
    else field.checked = saved === "true";
  } catch { /* Use defaults. */ }
  field.onchange();
}

window.addEventListener("message", event => {
  if (port || event.data !== "FE11" || event.ports.length !== 1) return;
  port = event.ports[0];
  port.onmessage = ({data}) => {
    const update = JSON.parse(data);
    if ("report" in update) {
      if (panel.open && page === "report") {
        $("#output").textContent = update.report;
        $("#output").scrollTop = $("#output").scrollHeight;
      }
      return;
    }
    const progressOnly = state.busy && update.busy;
    state = update;
    if (progressOnly) {
      $("#status").textContent = state.status;
      return;
    }
    showSystem(stage.classList.contains("host"));
    render();
    if (panel.open && page === "report" && !update.busy) send("report");
  };
  send("ready");
});
const clock = new Intl.DateTimeFormat(undefined, {weekday:"short", hour:"numeric", minute:"2-digit"});
function tick() {
  $("time").textContent = clock.format(new Date());
  setTimeout(tick, 60000 - Date.now() % 60000);
}
tick();
