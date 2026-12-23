import { Channel, invoke } from "@tauri-apps/api/core";

type AppError = { code: "invalidInput"; message: string } | { code: "internal" };
type Progress =
  | { event: "step"; data: { done: number; total: number } }
  | { event: "finished" };

export const addNote = (bodyText: string) => invoke<number>("add_note", { note: { bodyText } });

export function exportNotes(onEvent: (progress: Progress) => void) {
  const onProgress = new Channel<Progress>();
  onProgress.onmessage = onEvent;
  return invoke<void>("export_notes", { onProgress });
}

window.addEventListener("DOMContentLoaded", async () => {
  try {
    const count = await addNote("first note");
    document.body.dataset.notes = String(count);
    await exportNotes((progress) => console.log(progress));
  } catch (error) {
    console.error((error as AppError).code);
  }
});
