export type CapturedImage = { width: number; height: number; pngBase64: string };
export const MAX_PENDING_IMAGES = 8;
export type ImageQueue = { attachment: CapturedImage | null; pending: CapturedImage[]; warning: string };
export const initialImageQueue: ImageQueue = { attachment: null, pending: [], warning: "" };
export type ImageAction = { type: "restore"; state: ImageQueue } | { type: "receive"; image: CapturedImage } | { type: "accept" | "reject" | "remove" | "dismiss" };
export function imageQueueReducer(state: ImageQueue, action: ImageAction): ImageQueue {
  switch (action.type) {
    case "restore": return action.state;
    case "receive":
      if (!state.attachment) return { ...state, attachment: action.image };
      if (state.pending.length >= MAX_PENDING_IMAGES) return { ...state, warning: "Cola llena: no se incorporó la última imagen. Resuelve las pendientes y vuelve a capturarla." };
      return { ...state, pending: [...state.pending, action.image] };
    case "accept":
      if (!state.pending.length) return state;
      return { ...state, attachment: state.pending[0], pending: state.pending.slice(1) };
    case "reject":
      return { ...state, pending: state.pending.slice(1) };
    case "remove":
      return { ...state, attachment: state.pending[0] ?? null, pending: state.pending.slice(1) };
    case "dismiss": return { ...state, warning: "" };
  }
}
