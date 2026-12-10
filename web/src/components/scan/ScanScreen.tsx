'use client';

// Pantalla Escanear: se fotografían las 6 caras en orden fijo y el núcleo en
// Rust detecta el color de cada casilla. Las dudosas parpadean y cualquier
// casilla se puede corregir tocándola en el esquema y eligiendo su color.
// El usuario también ajusta aquí los colores de su cubo.

import { useRouter } from 'next/navigation';
import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { Camera, Upload } from 'lucide-react';
import { useShallow } from 'zustand/react/shallow';
import { callCore } from '@/lib/core/client';
import { FACE_LETTERS, FACE_NAMES, SCAN_ORDER, hexToRgb } from '@/lib/cube';
import { useApp } from '@/lib/store';
import { FaceColors } from '../FaceColors';
import { CubeNet } from './CubeNet';
import { Viewfinder, type Source, type ViewfinderHandle } from './Viewfinder';
import styles from './Scan.module.css';

interface Detection {
  labels: number[];
  doubtful: boolean[];
}

export function ScanScreen() {
  const router = useRouter();
  const { size: n, palette, setFacelets } = useApp(
    useShallow((s) => ({ size: s.size, palette: s.palette, setFacelets: s.setFacelets })),
  );
  const nn = n * n;

  const viewfinder = useRef<ViewfinderHandle>(null);
  const fileInput = useRef<HTMLInputElement>(null);
  const [source, setSource] = useState<Source>('sample');
  const [stream, setStream] = useState<MediaStream | null>(null);
  const [image, setImage] = useState<HTMLImageElement | null>(null);
  const [message, setMessage] = useState<string | null>(null);

  const [sampleCube, setSampleCube] = useState<number[] | null>(null);
  const [sampleSeed, setSampleSeed] = useState(1);
  const [samples, setSamples] = useState<Map<number, number[]>>(new Map());
  const [detection, setDetection] = useState<Detection | null>(null);
  const [overrides, setOverrides] = useState<Map<number, number>>(new Map());
  const [busy, setBusy] = useState(false);
  const [justCaptured, setJustCaptured] = useState(false);
  const [note, setNote] = useState<string | null>(null);
  /** Casilla del esquema cuyo color se está eligiendo. */
  const [picking, setPicking] = useState<number | null>(null);

  const step = samples.size; // caras ya fotografiadas (el orden es fijo)
  const done = step >= 6;
  const current = done ? null : SCAN_ORDER[step];

  const reset = useCallback(() => {
    setSamples(new Map());
    setDetection(null);
    setOverrides(new Map());
    setPicking(null);
    setJustCaptured(false);
    setNote(null);
    callCore('scramble', { n }).then((r) => setSampleCube(r.facelets));
    setSampleSeed((s) => s + 1);
  }, [n]);

  // Tamaño nuevo: escaneo nuevo.
  useEffect(() => {
    reset();
  }, [reset]);

  // La cámara se libera al salir de la pantalla o al cambiar de fuente.
  useEffect(() => () => stream?.getTracks().forEach((t) => t.stop()), [stream]);

  const startCamera = async () => {
    setMessage(null);
    if (!navigator.mediaDevices?.getUserMedia) {
      setMessage('La cámara necesita una conexión segura (HTTPS). Sube una foto en su lugar.');
      return;
    }
    try {
      const s = await navigator.mediaDevices.getUserMedia({
        video: { facingMode: { ideal: 'environment' }, width: { ideal: 1280 }, height: { ideal: 960 } },
        audio: false,
      });
      setStream(s);
      setSource('camera');
    } catch (e) {
      const denied = e instanceof DOMException && e.name === 'NotAllowedError';
      setMessage(
        denied
          ? 'Se bloqueó el acceso a la cámara. Permítelo en los ajustes del navegador o sube una foto.'
          : 'No se encontró ninguna cámara. Sube una foto en su lugar.',
      );
    }
  };

  const onFile = (file: File | undefined) => {
    if (!file) return;
    const url = URL.createObjectURL(file);
    const img = new Image();
    img.onload = () => {
      setImage(img);
      setSource('upload');
      setStream(null);
      setMessage(null);
      URL.revokeObjectURL(url);
    };
    img.onerror = () => setMessage('Ese archivo no se pudo abrir como imagen.');
    img.src = url;
  };

  const takePhoto = async () => {
    if (!current || busy) return;
    if (source === 'upload' && !image) {
      fileInput.current?.click();
      return;
    }
    const shot = viewfinder.current?.capture();
    if (!shot) {
      setMessage('La cámara aún no está lista. Inténtalo de nuevo en un momento.');
      return;
    }
    setBusy(true);
    try {
      const faceSamples = await callCore('sample', { ...shot, n }, [shot.rgba.buffer]);
      const nextSamples = new Map(samples).set(current.face, faceSamples);
      const faces = [...nextSamples.keys()];
      const result = await callCore('classify', {
        n,
        faces,
        samples: faces.flatMap((f) => nextSamples.get(f)!),
        palette: palette.flatMap(hexToRgb),
      });
      // Se pasa a orden de pegatinas del cubo (cara·N² + casilla).
      const labels = new Array<number>(6 * nn).fill(-1);
      const doubtful = new Array<boolean>(6 * nn).fill(false);
      faces.forEach((face, k) => {
        for (let i = 0; i < nn; i++) {
          labels[face * nn + i] = result.labels[k * nn + i];
          doubtful[face * nn + i] = result.doubtful[k * nn + i];
        }
      });
      setSamples(nextSamples);
      setDetection({ labels, doubtful });
      setJustCaptured(true);
      setNote(null);
      setSampleSeed((s) => s + 1);
    } catch (e) {
      setMessage(e instanceof Error ? e.message : String(e));
    } finally {
      setBusy(false);
    }
  };

  useEffect(() => {
    if (!justCaptured) return;
    const t = setTimeout(() => setJustCaptured(false), 1400);
    return () => clearTimeout(t);
  }, [justCaptured, step]);

  // Estado final = detección + correcciones del usuario.
  const labels = useMemo(() => {
    const base = detection?.labels ?? new Array<number>(6 * nn).fill(-1);
    return base.map((l, i) => overrides.get(i) ?? l);
  }, [detection, overrides, nn]);
  const doubtful = useMemo(
    () => (detection?.doubtful ?? []).map((d, i) => d && !overrides.has(i)),
    [detection, overrides],
  );
  const unsure = doubtful.filter(Boolean).length;

  const fix = (index: number, color: number) => {
    setOverrides((o) => new Map(o).set(index, color));
    setPicking(null);
    setNote('Casilla corregida');
  };

  const finish = () => {
    setFacelets(n, labels);
    router.push('/');
  };

  const sampleColors = useMemo(() => {
    // Al terminar seguimos mostrando la última cara para que el visor no quede vacío.
    const face = (current ?? SCAN_ORDER[SCAN_ORDER.length - 1]).face;
    if (!sampleCube) return null;
    return sampleCube.slice(face * nn, (face + 1) * nn).map((c) => palette[c]);
  }, [sampleCube, current, nn, palette]);

  const status = note ?? (done ? '6 de 6' : `Cara ${step + 1} de 6`);
  const title = current ? `${FACE_NAMES[current.face]} (${FACE_LETTERS[current.face]})` : '¡Cubo completo!';
  const hint = current
    ? `Centra la cara ${FACE_NAMES[current.face]} en el recuadro, con ${current.hold}`
    : 'Revisa el esquema y pulsa «Ver en 3D y resolver».';

  const netHint =
    step === 0
      ? 'Las caras aparecerán aquí a medida que las fotografíes.'
      : unsure > 0
        ? `${unsure} ${unsure === 1 ? 'casilla dudosa' : 'casillas dudosas'}. Toca una casilla que parpadea para elegir su color.`
        : 'Todo bien. Si una casilla no coincide con tu cubo, tócala para corregirla.';

  return (
    <main className="workspace">
      <section className={styles.stage} aria-labelledby="scan-title">
        <header className={styles.header}>
          <div className={styles.heading}>
            <p className="t-status status-line" role="status">
              {status}
            </p>
            <h1 id="scan-title" className={`t-display ${styles.title}`}>
              {title}
            </h1>
            <p className="muted">{hint}</p>
          </div>
          {source === 'sample' && <span className={`t-status ${styles.sampleTag}`}>Cubo de ejemplo</span>}
        </header>

        <Viewfinder
          ref={viewfinder}
          n={n}
          source={source}
          stream={stream}
          image={image}
          sampleColors={source === 'sample' ? sampleColors : null}
          sampleSeed={sampleSeed}
          badge={justCaptured ? 'Cara capturada' : done ? 'Todas las caras capturadas' : 'Listo para escanear'}
          message={message}
        />

        <div className={styles.controls}>
          <button
            type="button"
            className={`btn btn-primary t-button ${styles.shutter}`}
            onClick={takePhoto}
            disabled={done || busy}
          >
            <Camera size={22} strokeWidth={2} aria-hidden="true" />
            Tomar foto
          </button>
          <button type="button" className="btn" onClick={startCamera} aria-pressed={source === 'camera'}>
            <Camera size={20} strokeWidth={2} aria-hidden="true" />
            Usar cámara
          </button>
          <button type="button" className="btn" onClick={() => fileInput.current?.click()} aria-pressed={source === 'upload'}>
            <Upload size={20} strokeWidth={2} aria-hidden="true" />
            Subir foto
          </button>
          <input
            ref={fileInput}
            type="file"
            accept="image/*"
            className="visually-hidden"
            tabIndex={-1}
            onChange={(e) => {
              onFile(e.target.files?.[0]);
              e.target.value = '';
            }}
          />
        </div>
      </section>

      <aside className="side-panel" aria-label="Progreso del escaneo">
        <section className="panel-section" aria-labelledby="scanned-title">
          <h2 id="scanned-title" className="t-title panel-title">
            Caras escaneadas
          </h2>
          <div className={styles.progressRow}>
            <progress className="progress" max={6} value={step} aria-label="Caras escaneadas" />
            <span className="t-move muted">{step} / 6</span>
          </div>
          <CubeNet
            n={n}
            labels={labels}
            doubtful={doubtful}
            palette={palette}
            currentFace={current?.face ?? null}
            selected={picking}
            onTap={(i) => setPicking((p) => (p === i ? null : i))}
          />
          {picking !== null ? (
            <div className={styles.picker}>
              <p className="t-small" id="picker-title">
                Elige el color de la casilla
              </p>
              <div className={styles.pickerSwatches} role="group" aria-labelledby="picker-title">
                {palette.map((hex, c) => (
                  <button
                    key={c}
                    type="button"
                    className={styles.pickerSwatch}
                    style={{ background: hex }}
                    aria-pressed={labels[picking] === c}
                    aria-label={`Color de ${FACE_NAMES[c]}`}
                    onClick={() => fix(picking, c)}
                  />
                ))}
                <button type="button" className="text-link t-small" onClick={() => setPicking(null)}>
                  Cancelar
                </button>
              </div>
            </div>
          ) : (
            <p className="muted">{netHint}</p>
          )}
        </section>

        <FaceColors
          title="Colores de tu cubo"
          hint="Ajusta cada color al de tus pegatinas: el esquema los usa y la detección los toma como referencia."
        />

        <section className="panel-section" aria-labelledby="tips-title">
          <h2 id="tips-title" className="t-title panel-title">
            Para una buena foto
          </h2>
          <ul className={styles.tips}>
            <li>Luz uniforme, sin reflejos ni sombras marcadas.</li>
            <li>Que la cara del cubo llene el recuadro.</li>
            <li>Gira el cubo en el orden indicado.</li>
          </ul>
        </section>

        <div className={`panel-section ${styles.finishBar}`}>
          <button type="button" className="btn btn-primary t-button" onClick={finish} disabled={!done}>
            Ver en 3D y resolver
          </button>
          <button type="button" className={`text-link ${styles.restart}`} onClick={reset}>
            Empezar de nuevo
          </button>
        </div>
      </aside>
    </main>
  );
}
