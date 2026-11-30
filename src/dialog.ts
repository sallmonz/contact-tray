import { open } from "@tauri-apps/plugin-dialog";
import { setDialogOpen } from "./api";

/**
 * Native folder picker. The window hides on blur, so the backend must know a
 * dialog is open: always paired set_dialog_open(true) ... (false) in finally.
 */
export async function pickFolder(): Promise<string | null> {
  await setDialogOpen(true);
  try {
    const picked = await open({ directory: true, multiple: false });
    return typeof picked === "string" ? picked : null;
  } finally {
    await setDialogOpen(false).catch(() => {});
  }
}
