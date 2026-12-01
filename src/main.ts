import { listen } from "@tauri-apps/api/event";
import "./style.css";
import { errCode } from "./api";
import { createController } from "./controller";
import { errorKey } from "./errors";

const app = document.getElementById("app") as HTMLElement;
const controller = createController(app, {
  listen: (name, cb) => listen(name, cb),
  systemLocale: navigator.language,
});
void controller.start().catch((e) => {
  // Last-resort: show something rather than a blank window.
  app.textContent = errorKey(errCode(e));
});
