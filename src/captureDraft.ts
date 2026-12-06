import type { CapturedImage } from "./imageQueue";
export type CaptureDraft = { title: string; text: string; attachment: CapturedImage | null; pending: CapturedImage[] };
export const emptyDraft: CaptureDraft = { title: "", text: "", attachment: null, pending: [] };
export function isEmptyDraft(draft: CaptureDraft): boolean {
  return !draft.title.trim() && !draft.text.trim() && !draft.attachment && !draft.pending.length;
}
export type CaptureSummary = { id: number; title: string; preview: string; imageCount: number; createdAt: string };

// One writer in flight; changes made during a write are coalesced into the newest snapshot.
// Failure stops the pump until a new edit or explicit retry; it never silently marks a write saved.
export function createDraftWriter<T>(write: (value: T) => Promise<void>, report: (state: "saving" | "saved" | "error", error?: unknown) => void) {
  let next: { value: T } | undefined;
  let running = false;
  async function pump() {
    if (running || !next) return;
    running = true;
    report("saving");
    try {
      while (next) {
        const job = next;
        next = undefined;
        try { await write(job.value); }
        catch (error) {
          // Retain the newest snapshot even if an earlier write failed.
          if (!next) next = job;
          report("error", error);
          return;
        }
      }
      report("saved");
    } finally { running = false; }
  }
  return { submit(value: T) { next = { value }; void pump(); }, retry() { void pump(); } };
}
