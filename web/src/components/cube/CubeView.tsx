'use client';

// Cubo 3D con React Three Fiber.
//
// - Cada cubito es un grupo (cuerpo redondeado + sus pegatinas). Las
//   pegatinas usan material sin iluminación para que el color sea exacto.
// - Un giro anima los cubitos de la capa alrededor del eje de la cara y, al
//   terminar, el padre cambia el estado: en ese mismo commit los cubitos
//   vuelven a su sitio con los colores nuevos (sin parpadeo).
// - La cámara orbita al arrastrar, salvo mientras gira una capa.

import { Canvas, useFrame, useThree, type ThreeEvent } from '@react-three/fiber';
import { useEffect, useLayoutEffect, useMemo, useRef } from 'react';
import * as THREE from 'three';
import { OrbitControls } from 'three/examples/jsm/controls/OrbitControls.js';
import { RoundedBoxGeometry } from 'three/examples/jsm/geometries/RoundedBoxGeometry.js';
import { COLOR } from '@/design/tokens';
import { turnEase } from '@/lib/easing';
import { NORMALS, parseMove, stickerGeometry, type Size, type Vec3 } from '@/lib/cube';

export interface Turn {
  id: number;
  move: string;
  /** Duración en ms; 0 aplica el giro sin animación. */
  duration: number;
}

export interface CubeViewProps {
  n: Size;
  facelets: readonly number[];
  palette: readonly string[];
  turn: Turn | null;
  onTurnEnd: (id: number) => void;
  /** Si se pasa, tocar una pegatina la pinta. */
  onStickerTap?: (index: number) => void;
}

// Vista inicial: Arriba, Frente y Derecha a la vista (−26° de inclinación, −36° de giro).
const TILT = (26 * Math.PI) / 180;
const YAW = (36 * Math.PI) / 180;

export default function CubeView(props: CubeViewProps) {
  const distance = props.n * 4.3;
  const position: Vec3 = [
    distance * Math.cos(TILT) * Math.sin(YAW),
    distance * Math.sin(TILT),
    distance * Math.cos(TILT) * Math.cos(YAW),
  ];
  return (
    <Canvas
      flat
      frameloop="demand"
      dpr={[1, 2]}
      camera={{ position, fov: 30, near: 0.1, far: 200 }}
      gl={{ antialias: true, alpha: true }}
      style={{ touchAction: 'none' }}
    >
      <ambientLight intensity={1.1} />
      <directionalLight position={[5, 9, 7]} intensity={2.2} />
      <directionalLight position={[-6, -3, -5]} intensity={0.5} />
      <Cube {...props} />
      <Controls locked={props.turn !== null} />
    </Canvas>
  );
}

interface Cubie {
  doubled: Vec3;
  base: THREE.Vector3;
  stickers: { index: number; position: THREE.Vector3; quaternion: THREE.Quaternion }[];
}

function buildCubies(n: number): Cubie[] {
  const map = new Map<string, Cubie>();
  const forward = new THREE.Vector3(0, 0, 1);
  for (let i = 0; i < 6 * n * n; i++) {
    const { pos, normal } = stickerGeometry(n, i);
    const doubled: Vec3 = [pos[0] - normal[0], pos[1] - normal[1], pos[2] - normal[2]];
    const key = doubled.join(',');
    let cubie = map.get(key);
    if (!cubie) {
      cubie = { doubled, base: new THREE.Vector3(doubled[0] / 2, doubled[1] / 2, doubled[2] / 2), stickers: [] };
      map.set(key, cubie);
    }
    const nv = new THREE.Vector3(...normal);
    cubie.stickers.push({
      index: i,
      position: nv.clone().multiplyScalar(0.492),
      quaternion: new THREE.Quaternion().setFromUnitVectors(forward, nv),
    });
  }
  return [...map.values()];
}

function roundedSquare(size: number, radius: number): THREE.ShapeGeometry {
  const h = size / 2;
  const s = new THREE.Shape();
  s.moveTo(-h + radius, -h);
  s.lineTo(h - radius, -h);
  s.quadraticCurveTo(h, -h, h, -h + radius);
  s.lineTo(h, h - radius);
  s.quadraticCurveTo(h, h, h - radius, h);
  s.lineTo(-h + radius, h);
  s.quadraticCurveTo(-h, h, -h, h - radius);
  s.lineTo(-h, -h + radius);
  s.quadraticCurveTo(-h, -h, -h + radius, -h);
  return new THREE.ShapeGeometry(s, 6);
}

interface Animation {
  id: number;
  axis: THREE.Vector3;
  angle: number;
  groups: THREE.Group[];
  start: number;
  duration: number;
  done: boolean;
}

const tmpQ = new THREE.Quaternion();

function Cube({ n, facelets, palette, turn, onTurnEnd, onStickerTap }: CubeViewProps) {
  const invalidate = useThree((s) => s.invalidate);
  const gl = useThree((s) => s.gl);
  const cubies = useMemo(() => buildCubies(n), [n]);
  const groups = useRef<(THREE.Group | null)[]>([]);
  const anim = useRef<Animation | null>(null);
  const onEnd = useRef(onTurnEnd);
  onEnd.current = onTurnEnd;

  const bodyGeometry = useMemo(() => new RoundedBoxGeometry(0.97, 0.97, 0.97, 4, 0.09), []);
  const stickerGeometry = useMemo(() => roundedSquare(0.84, 0.08), []);
  const bodyMaterial = useMemo(
    () => new THREE.MeshStandardMaterial({ color: COLOR['cube-body'], roughness: 0.42, metalness: 0.25 }),
    [],
  );
  const paletteKey = palette.join(',');
  const stickerMaterials = useMemo(
    () => paletteKey.split(',').map((hex) => new THREE.MeshBasicMaterial({ color: hex })),
    [paletteKey],
  );
  const unknownMaterial = useMemo(() => new THREE.MeshBasicMaterial({ color: COLOR['surface-2'] }), []);

  useEffect(() => () => stickerMaterials.forEach((m) => m.dispose()), [stickerMaterials]);
  useEffect(
    () => () => {
      bodyGeometry.dispose();
      stickerGeometry.dispose();
      bodyMaterial.dispose();
      unknownMaterial.dispose();
    },
    [bodyGeometry, stickerGeometry, bodyMaterial, unknownMaterial],
  );

  // En cada cambio de estado o de giro: cubitos a su sitio y, si toca, arranca el giro.
  useLayoutEffect(() => {
    cubies.forEach((c, i) => {
      const g = groups.current[i];
      if (g) {
        g.position.copy(c.base);
        g.quaternion.identity();
      }
    });
    anim.current = null;
    if (turn) {
      const { face, wide, turns } = parseMove(turn.move);
      const normal = NORMALS[face];
      const threshold = n + 1 - 2 * (wide ? 2 : 1);
      const moving = cubies.flatMap((c, i) => {
        const d = c.doubled[0] * normal[0] + c.doubled[1] * normal[1] + c.doubled[2] * normal[2];
        const g = groups.current[i];
        return d >= threshold && g ? [g] : [];
      });
      anim.current = {
        id: turn.id,
        axis: new THREE.Vector3(...normal),
        // Horario mirando la cara = ángulo negativo alrededor de su normal.
        angle: turns === 3 ? Math.PI / 2 : (-Math.PI / 2) * turns,
        groups: moving,
        start: performance.now(),
        duration: turn.duration,
        done: false,
      };
    }
    invalidate();
  }, [facelets, turn, cubies, n, invalidate]);

  useFrame(() => {
    const a = anim.current;
    if (!a || a.done) return;
    const t = a.duration <= 0 ? 1 : Math.min(1, (performance.now() - a.start) / a.duration);
    tmpQ.setFromAxisAngle(a.axis, a.angle * turnEase(t));
    for (const g of a.groups) {
      g.position.copy(g.userData.base as THREE.Vector3).applyQuaternion(tmpQ);
      g.quaternion.copy(tmpQ);
    }
    if (t >= 1) {
      a.done = true;
      onEnd.current(a.id);
    } else {
      invalidate();
    }
  });

  const paintable = Boolean(onStickerTap) && !turn;

  const handleClick = (index: number) => (e: ThreeEvent<MouseEvent>) => {
    if (!paintable) return;
    e.stopPropagation();
    // Un arrastre para girar la cámara no cuenta como toque.
    if (e.delta > 6) return;
    onStickerTap?.(index);
  };

  return (
    <group>
      {cubies.map((c, i) => (
        <group
          key={c.doubled.join(',')}
          ref={(g) => {
            groups.current[i] = g;
          }}
          position={c.base}
          userData={{ base: c.base }}
        >
          <mesh geometry={bodyGeometry} material={bodyMaterial} />
          {c.stickers.map((s) => (
            <mesh
              key={s.index}
              geometry={stickerGeometry}
              material={stickerMaterials[facelets[s.index]] ?? unknownMaterial}
              position={s.position}
              quaternion={s.quaternion}
              onClick={handleClick(s.index)}
              onPointerOver={() => {
                if (paintable) gl.domElement.style.cursor = 'pointer';
              }}
              onPointerOut={() => {
                gl.domElement.style.cursor = 'grab';
              }}
            />
          ))}
        </group>
      ))}
    </group>
  );
}

function Controls({ locked }: { locked: boolean }) {
  const camera = useThree((s) => s.camera);
  const gl = useThree((s) => s.gl);
  const invalidate = useThree((s) => s.invalidate);
  const controls = useRef<OrbitControls | null>(null);
  const width = useThree((s) => s.size.width);
  const height = useThree((s) => s.size.height);

  // Con frameloop="demand" pedimos un fotograma al cambiar el tamaño del lienzo.
  useEffect(() => invalidate(), [width, height, invalidate]);

  useEffect(() => {
    const c = new OrbitControls(camera, gl.domElement);
    c.enablePan = false;
    c.enableZoom = false;
    c.enableDamping = false;
    c.rotateSpeed = 0.85;
    c.target.set(0, 0, 0);
    c.update();
    const onChange = () => invalidate();
    c.addEventListener('change', onChange);
    gl.domElement.style.cursor = 'grab';
    controls.current = c;
    return () => {
      c.removeEventListener('change', onChange);
      c.dispose();
      controls.current = null;
    };
  }, [camera, gl, invalidate]);

  // La cámara y una capa nunca se mueven a la vez.
  useEffect(() => {
    if (controls.current) controls.current.enabled = !locked;
  }, [locked]);

  return null;
}
