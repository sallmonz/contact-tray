import { invoke } from "@tauri-apps/api/core";

// Placeholder: Task 8 replaces this with the real views.
const app = document.getElementById("app");
if (app) {
  const h1 = document.createElement("h1");
  h1.textContent = "Contact Tray";
  app.appendChild(h1);
}

invoke("get_app_state")
  .then((state) => console.log("app state", state))
  .catch((err) => console.error("get_app_state failed", err));
