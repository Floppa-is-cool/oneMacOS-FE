// SPDX-License-Identifier: MIT
// node fe/preview.mjs > /tmp/OneMacOS-FE.html
// Build an offline tour outside the Android asset tree. No device APIs are used.
import { readFileSync } from "node:fs";

const read = file => readFileSync(new URL("./android/assets/home/" + file, import.meta.url));
const types = { webp: "image/webp", jpg: "image/jpeg", png: "image/png", woff2: "font/woff2" };
const embed = (file, ext) => "data:" + types[ext] + ";base64," + read(file).toString("base64");

function tour() {
  const { port1, port2 } = new MessageChannel();
  const sequence = ["SETUP", "PREPARE", "CHECK", "BOOT"];
  const demo = {
    step: sequence[0], busy: false, eligible: true, model: "SM-X520 · gts10fewifi",
    system: "Android (sample)", gpu: "Vulkan 1.3", chip: "Exynos 1580",
    storage: "80 GB available (sample)", status: "Preview only. Tap through the steps without changing your device."
  };
  port1.onmessage = ({ data }) => {
    if (data === "report") {
      port1.postMessage(JSON.stringify({
        report: "Offline preview\n\nOn the tablet this view shows display modes, input devices, preflight results and any session logs you request."
      }));
      return;
    }
    if (data === "advance:" + demo.step) {
      demo.step = sequence[(sequence.indexOf(demo.step) + 1) % sequence.length];
      demo.status = demo.step === "SETUP" ?
        "Tour complete. On the tablet, Android asks for a real finger tap and confirmation before switching." :
        "Preview only. Steps are simulated and no files are downloaded.";
    } else if (data !== "ready") {
      demo.status = "Available only in the Android app. This preview has no access to your tablet or reports.";
    }
    port1.postMessage(JSON.stringify(demo));
  };
  window.postMessage("FE12", "*", [port2]);
}

const page = read("index.html").toString()
  .replace('<link rel="stylesheet" href="style.css">', () => "<style>" + read("style.css") + "</style>")
  .replace('<script defer src="switcher.js"></script>', "")
  .replace(/assets\/[\w.-]+\.(jpg|png|webp|woff2)/g, embed)
  .replace("script-src 'self'; style-src 'self'; img-src 'self'; font-src 'self'",
    "script-src 'unsafe-inline'; style-src 'unsafe-inline'; img-src 'self' data:; font-src data:")
  .replace("Running One UI", "Preview")
  .replace("</body>", () => "<script>\n" + read("switcher.js") + "\n(" + tour + ")();\n</script>\n</body>");
process.stdout.write(page + "\n<!--\n" + read("Credits.txt").toString().replaceAll("--", "—") + "\n-->\n");
