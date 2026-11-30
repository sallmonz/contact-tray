import { open } from "@tauri-apps/plugin-dialog";
import { setDialogOpen } from "./api";

/**
 * Native folder picker. The window hides on blur, so the backend must know a
 * dialog is open: always paired set_dialog_open(true) ... (false) in finally.
 */
export async function pickFolder(defaultPath?: string | null): Promise<string | null> {
  await setDialogOpen(true);
  try {
    const picked = await open({
      directory: true,
      multiple: false,
      canCreateDirectories: true,
      ...(defaultPath ? { defaultPath } : {}),
    });
    return typeof picked === "string" ? picked : null;
  } finally {
    await setDialogOpen(false).catch(() => {});
  }
}
