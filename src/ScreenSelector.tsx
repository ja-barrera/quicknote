import { useEffect, useRef, useState } from "react";
import type { PointerEvent } from "react";
import { invoke } from "@tauri-apps/api/core";
import "./ScreenSelector.css";

type Frame = { width: number; height: number; pngBase64: string };
type Point = { x: number; y: number };
type Region = { x: number; y: number; width: number; height: number };
function region(a: Point, b: Point): Region {
  return { x: Math.min(a.x,b.x), y: Math.min(a.y,b.y), width: Math.abs(a.x-b.x), height: Math.abs(a.y-b.y) };
}
export default function ScreenSelector() {
  const [frame,setFrame] = useState<Frame | null>(null);
  const [loaded,setLoaded] = useState(false);
  const [box,setBox] = useState<Region | null>(null);
  const [busy,setBusy] = useState(false);
  const [error,setError] = useState("");
  const origin = useRef<Point | null>(null);
  const working = useRef(false);
  const panel = useRef<HTMLDivElement>(null);
  const loadId = useRef(0);
  function reset() { ++loadId.current; origin.current=null; setFrame(null); setLoaded(false); setBox(null); setError(""); }
  async function load() {
    const id = ++loadId.current;
    setLoaded(false); setBox(null); setError(""); origin.current=null;
    try {
      const data = await invoke<Frame | null>("screen_preview");
      if (id === loadId.current) setFrame(data);
    } catch (cause) { if (id === loadId.current) setError(String(cause)); }
  }
  async function cancel() {
    if (working.current) return;
    try { await invoke("cancel_screen_selection"); reset(); }
    catch (cause) { setError(String(cause)); }
  }
  useEffect(() => {
    const focus = () => { if (!working.current) void load(); };
    const blur = () => { origin.current=null; setBox(null); };
    const key = (e: KeyboardEvent) => { if(e.key === "Escape") { e.preventDefault(); void cancel(); } };
    window.addEventListener("focus",focus); window.addEventListener("blur",blur); window.addEventListener("keydown",key);
    if(document.hasFocus()) void load();
    return () => { ++loadId.current; window.removeEventListener("focus",focus); window.removeEventListener("blur",blur); window.removeEventListener("keydown",key); };
  }, []);
  function point(e: PointerEvent<HTMLDivElement>): Point {
    const r = panel.current!.getBoundingClientRect();
    return { x: Math.min(frame!.width,Math.max(0,Math.round((e.clientX-r.left)*frame!.width/r.width))), y: Math.min(frame!.height,Math.max(0,Math.round((e.clientY-r.top)*frame!.height/r.height))) };
  }
  function down(e: PointerEvent<HTMLDivElement>) {
    if (!frame || !loaded || working.current || e.button!==0) return;
    e.preventDefault(); origin.current=point(e); setBox(region(origin.current,origin.current)); e.currentTarget.setPointerCapture(e.pointerId);
  }
  function move(e: PointerEvent<HTMLDivElement>) { if(origin.current && frame) setBox(region(origin.current,point(e))); }
  async function up(e: PointerEvent<HTMLDivElement>) {
    if(!origin.current || !frame || working.current) return;
    const selected=region(origin.current,point(e)); origin.current=null;
    if (selected.width<2 || selected.height<2) { setBox(null); return; }
    setBox(selected); working.current=true; setBusy(true);
    try { await invoke("finish_screen_selection",selected); reset(); }
    catch(cause) { setError(String(cause)); setBox(null); }
    finally { working.current=false; setBusy(false); }
  }
  const pct=(n:number,d:number)=>`${100*n/d}%`;
  return <div className="screen-selector" ref={panel} onPointerDown={down} onPointerMove={move} onPointerUp={e=>void up(e)} onPointerCancel={()=>{origin.current=null;setBox(null);}}>
    {frame && <img key={frame.pngBase64.slice(0,80)+String(loadId.current)} className="screen-frame" src={`data:image/png;base64,${frame.pngBase64}`} alt="" draggable={false} onLoad={()=>setLoaded(true)} onError={()=>setError("No se pudo mostrar la captura.")} />}
    {!box && <div className="screen-shade" />}
    {box && frame && <div className="screen-region" style={{left:pct(box.x,frame.width),top:pct(box.y,frame.height),width:pct(box.width,frame.width),height:pct(box.height,frame.height)}}><span>{box.width} × {box.height} px</span></div>}
    <div className="screen-toolbar" onPointerDown={e=>e.stopPropagation()}>
      <span>{error || (busy ? "Preparando recorte…" : loaded ? "Arrastra para seleccionar una región · Esc para cancelar" : "Cargando captura…")}</span>
      <button disabled={busy} onClick={()=>void cancel()}>Cancelar</button>
    </div>
  </div>;
}
