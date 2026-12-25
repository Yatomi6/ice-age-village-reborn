import Phaser from 'phaser';
import { HABITATS } from '../core/data/habitats';
import { SPECIES } from '../core/data/species';
import type { HabitatDef, SpeciesDef } from '../core/types';

export const TILE = 96;

function keySpecies(id: string) {
  return `sp_${id}`;
}
function keyHabitat(id: string) {
  return `hb_${id}`;
}

/** Generate all procedural textures once (called from BootScene). */
export function buildTextures(scene: Phaser.Scene): void {
  for (const sp of SPECIES) drawSpecies(scene, sp);
  for (const hb of HABITATS) drawHabitat(scene, hb);
  drawTerrain(scene);
  drawShadow(scene);
}

export { keySpecies, keyHabitat };

function drawShadow(scene: Phaser.Scene) {
  if (scene.textures.exists('shadow')) return;
  const g = scene.add.graphics();
  g.fillStyle(0x1b3550, 0.22);
  g.fillEllipse(40, 16, 80, 30);
  g.generateTexture('shadow', 80, 32);
  g.destroy();
}

function drawTerrain(scene: Phaser.Scene) {
  const W = 20 * TILE;
  const H = 14 * TILE;
  if (scene.textures.exists('terrain')) return;
  const g = scene.add.graphics();
  g.fillStyle(0xdff2fb, 1);
  g.fillRect(0, 0, W, H);

  // Soft snow drifts
  const drifts: [number, number, number, number, number][] = [
    [380, 260, 520, 320, 0xeefaff],
    [1250, 420, 640, 360, 0xeaf7ff],
    [700, 980, 700, 380, 0xe9f7ff],
    [1600, 1120, 520, 300, 0xf4fcff],
    [190, 900, 460, 300, 0xf2fbff],
  ];
  for (const [cx, cy, w, h, c] of drifts) {
    g.fillStyle(c, 0.85);
    g.fillEllipse(cx, cy, w, h);
  }

  // Frozen pond
  g.fillStyle(0xb5e4f7, 0.75);
  g.fillEllipse(1620, 230, 430, 230);
  g.fillStyle(0xd9f3fc, 0.6);
  g.fillEllipse(1620, 220, 350, 170);

  // Subtle grid
  g.lineStyle(1, 0x8fc4dc, 0.16);
  for (let x = 0; x <= 20; x++) g.lineBetween(x * TILE, 0, x * TILE, H);
  for (let y = 0; y <= 14; y++) g.lineBetween(0, y * TILE, W, y * TILE);

  // Scatter pines, rocks, snow mounds on a deterministic seed
  let seed = 1337;
  const rand = () => {
    seed = (seed * 16807) % 2147483647;
    return seed / 2147483647;
  };
  for (let i = 0; i < 70; i++) {
    const x = 40 + rand() * (W - 80);
    const y = 40 + rand() * (H - 80);
    const r = rand();
    if (r < 0.35) drawPine(g, x, y, 0.7 + rand() * 0.5);
    else if (r < 0.6) drawRock(g, x, y, 0.6 + rand() * 0.6);
    else {
      g.fillStyle(0xffffff, 0.7);
      g.fillEllipse(x, y, 40 + rand() * 50, 16 + rand() * 14);
    }
  }
  g.generateTexture('terrain', W, H);
  g.destroy();
}

function drawPine(g: Phaser.GameObjects.Graphics, x: number, y: number, s: number) {
  g.fillStyle(0x6d5a48, 0.9);
  g.fillRect(x - 4 * s, y - 12 * s, 8 * s, 22 * s);
  g.fillStyle(0x2f6b58, 1);
  g.fillTriangle(x, y - 70 * s, x - 28 * s, y - 24 * s, x + 28 * s, y - 24 * s);
  g.fillTriangle(x, y - 52 * s, x - 24 * s, y - 8 * s, x + 24 * s, y - 8 * s);
  g.fillStyle(0xeaf7ff, 0.9);
  g.fillTriangle(x, y - 70 * s, x - 14 * s, y - 44 * s, x + 14 * s, y - 44 * s);
}

function drawRock(g: Phaser.GameObjects.Graphics, x: number, y: number, s: number) {
  g.fillStyle(0x9fb6c8, 1);
  g.fillEllipse(x, y, 36 * s, 24 * s);
  g.fillStyle(0xc9dbe8, 0.9);
  g.fillEllipse(x - 4 * s, y - 5 * s, 20 * s, 11 * s);
}

function drawHabitat(scene: Phaser.Scene, def: HabitatDef) {
  const key = keyHabitat(def.id);
  if (scene.textures.exists(key)) return;
  const W = def.w * TILE;
  const H = def.h * TILE;
  const g = scene.add.graphics();
  const p = def.palette;
  const pad = 10;
  g.fillStyle(0x1c3b55, 0.18);
  g.fillRoundedRect(pad, pad + 8, W - pad * 2, H - pad * 2, 26);
  g.fillStyle(Phaser.Display.Color.HexStringToColor(p.ground).color, 1);
  g.fillRoundedRect(pad, pad, W - pad * 2, H - pad * 2, 26);
  g.lineStyle(7, Phaser.Display.Color.HexStringToColor(p.rim).color, 1);
  g.strokeRoundedRect(pad, pad, W - pad * 2, H - pad * 2, 26);
  g.lineStyle(3, 0xffffff, 0.5);
  g.strokeRoundedRect(pad + 9, pad + 9, W - pad * 2 - 18, H - pad * 2 - 18, 20);

  // Biome decoration
  const accent = Phaser.Display.Color.HexStringToColor(p.accent).color;
  const detail = Phaser.Display.Color.HexStringToColor(p.detail).color;
  const cx = W / 2;
  const cy = H / 2;
  switch (def.biome) {
    case 'ice':
      g.fillStyle(accent, 0.65);
      g.fillEllipse(cx, cy, W * 0.62, H * 0.5);
      g.fillStyle(detail, 0.9);
      for (let i = 0; i < 5; i++) {
        const a = (i / 5) * Math.PI * 2;
        g.fillTriangle(
          cx + Math.cos(a) * W * 0.34,
          cy + Math.sin(a) * H * 0.28 + 8,
          cx + Math.cos(a) * W * 0.34 - 9,
          cy + Math.sin(a) * H * 0.28 - 16,
          cx + Math.cos(a) * W * 0.34 + 9,
          cy + Math.sin(a) * H * 0.28 - 16,
        );
      }
      break;
    case 'forest':
      for (const [px, py] of [
        [0.18, 0.25],
        [0.82, 0.22],
        [0.15, 0.78],
        [0.84, 0.8],
      ]) {
        drawPine(g, W * px, H * py + 10, 0.55);
      }
      g.fillStyle(accent, 0.5);
      g.fillEllipse(cx, cy, W * 0.5, H * 0.42);
      break;
    case 'savanna':
      g.fillStyle(accent, 0.5);
      g.fillEllipse(cx, cy + H * 0.1, W * 0.72, H * 0.5);
      g.fillStyle(0x8a5a2b, 0.85);
      g.fillRect(W * 0.78, H * 0.22, 7, H * 0.32);
      g.fillStyle(0xa37a3c, 0.9);
      g.fillEllipse(W * 0.78 + 4, H * 0.2, W * 0.34, H * 0.14);
      break;
    case 'jungle':
      g.fillStyle(accent, 0.55);
      g.fillEllipse(cx, cy, W * 0.66, H * 0.5);
      g.fillStyle(detail, 0.85);
      for (const [px, py, r] of [
        [0.2, 0.24, 20],
        [0.8, 0.28, 24],
        [0.18, 0.78, 22],
        [0.82, 0.8, 18],
      ]) {
        g.fillCircle(W * px, H * py, r);
      }
      break;
    case 'dino':
      g.fillStyle(accent, 0.45);
      g.fillEllipse(cx, cy, W * 0.66, H * 0.5);
      g.fillStyle(detail, 0.85);
      for (let i = 0; i < 6; i++) {
        const x = W * (0.2 + i * 0.12);
        g.fillTriangle(x, H * 0.86, x - 10, H * 0.74, x + 10, H * 0.74);
      }
      break;
    case 'ocean':
      g.fillStyle(accent, 0.55);
      g.fillEllipse(cx, cy, W * 0.72, H * 0.56);
      g.lineStyle(3, detail, 0.8);
      for (let i = 0; i < 3; i++) {
        g.beginPath();
        for (let x = W * 0.2; x <= W * 0.8; x += 8) {
          const y = H * (0.36 + i * 0.14) + Math.sin(x / 14 + i) * 5;
          if (x === W * 0.2) g.moveTo(x, y);
          else g.lineTo(x, y);
        }
        g.strokePath();
      }
      break;
  }
  g.generateTexture(key, W, H);
  g.destroy();
}

function drawSpecies(scene: Phaser.Scene, sp: SpeciesDef) {
  const key = keySpecies(sp.id);
  if (scene.textures.exists(key)) return;
  const S = 128;
  const g = scene.add.graphics();
  const { body, belly, accent } = sp.palette;
  const B = Phaser.Display.Color.HexStringToColor(body).color;
  const BELLY = Phaser.Display.Color.HexStringToColor(belly).color;
  const ACC = Phaser.Display.Color.HexStringToColor(accent).color;
  const cy = 70;

  const eye = (x: number, y: number, r = 5) => {
    g.fillStyle(0x1f1a17, 1);
    g.fillCircle(x, y, r);
    g.fillStyle(0xffffff, 1);
    g.fillCircle(x - 1.5, y - 1.5, r * 0.35);
  };

  switch (sp.shape) {
    case 'mammoth': {
      g.fillStyle(B, 1);
      g.fillEllipse(56, cy, 72, 52);
      g.fillStyle(B, 1);
      g.fillCircle(88, 54, 24);
      g.fillStyle(BELLY, 0.85);
      g.fillEllipse(52, cy + 12, 48, 26);
      g.fillStyle(B, 1);
      g.fillRoundedRect(38, 86, 14, 24, 6);
      g.fillRoundedRect(64, 86, 14, 24, 6);
      g.lineStyle(10, B, 1);
      g.beginPath();
      g.moveTo(100, 62);
      g.lineTo(104, 82);
      g.lineTo(122, 88);
      g.strokePath();
      g.lineStyle(6, ACC, 1);
      g.beginPath();
      g.moveTo(92, 74);
      g.lineTo(114, 68);
      g.strokePath();
      g.fillStyle(B, 1);
      g.fillEllipse(74, 46, 18, 24);
      eye(94, 48);
      break;
    }
    case 'cat': {
      g.fillStyle(B, 1);
      g.fillEllipse(54, cy + 4, 70, 44);
      g.fillCircle(88, 56, 22);
      g.fillTriangle(72, 44, 80, 22, 90, 42);
      g.fillTriangle(94, 42, 102, 22, 108, 44);
      g.fillStyle(BELLY, 0.9);
      g.fillEllipse(52, cy + 14, 46, 22);
      g.fillRoundedRect(38, 86, 13, 22, 5);
      g.fillRoundedRect(62, 86, 13, 22, 5);
      g.fillStyle(B, 1);
      g.fillRoundedRect(88, 84, 12, 24, 5);
      g.fillStyle(ACC, 1);
      g.fillTriangle(92, 66, 96, 78, 100, 66);
      g.fillTriangle(100, 66, 104, 78, 108, 66);
      g.lineStyle(8, B, 1);
      g.beginPath();
      g.moveTo(20, cy);
      g.lineTo(6, cy - 18);
      g.strokePath();
      eye(94, 52);
      break;
    }
    case 'sloth': {
      g.fillStyle(B, 1);
      g.fillEllipse(56, cy + 4, 68, 54);
      g.fillCircle(88, 58, 21);
      g.fillStyle(BELLY, 0.9);
      g.fillEllipse(54, cy + 12, 46, 30);
      g.fillStyle(B, 1);
      g.fillRoundedRect(40, 84, 12, 26, 5);
      g.fillRoundedRect(62, 84, 12, 26, 5);
      g.fillStyle(ACC, 0.8);
      g.fillEllipse(56, 44, 40, 12);
      g.lineStyle(9, B, 1);
      g.beginPath();
      g.moveTo(28, cy + 2);
      g.lineTo(14, cy + 22);
      g.strokePath();
      eye(94, 56);
      g.fillStyle(0x1f1a17, 0.8);
      g.fillEllipse(94, 68, 12, 5);
      break;
    }
    case 'bird': {
      g.fillStyle(B, 1);
      g.fillEllipse(56, cy + 2, 54, 44);
      g.fillCircle(84, 48, 18);
      g.fillStyle(BELLY, 0.9);
      g.fillEllipse(54, cy + 12, 34, 24);
      g.fillStyle(ACC, 1);
      g.fillTriangle(100, 48, 122, 54, 100, 60);
      g.fillStyle(B, 1);
      g.fillEllipse(42, cy + 6, 26, 16);
      g.lineStyle(5, ACC, 1);
      g.lineBetween(52, 86, 48, 104);
      g.lineBetween(68, 86, 72, 104);
      eye(88, 44);
      break;
    }
    case 'dino': {
      g.fillStyle(B, 1);
      g.fillEllipse(54, cy + 4, 66, 46);
      g.fillRoundedRect(80, 26, 14, 40, 8);
      g.fillCircle(88, 28, 16);
      g.fillTriangle(24, cy, 4, cy - 26, 30, cy - 18);
      g.fillStyle(BELLY, 0.9);
      g.fillEllipse(54, cy + 14, 44, 22);
      g.fillStyle(B, 1);
      g.fillRoundedRect(38, 84, 14, 26, 6);
      g.fillRoundedRect(62, 84, 14, 26, 6);
      g.fillStyle(ACC, 1);
      for (let i = 0; i < 3; i++) g.fillTriangle(44 + i * 18, 44, 50 + i * 18, 32, 56 + i * 18, 44);
      eye(92, 24);
      break;
    }
    case 'reptile': {
      g.fillStyle(B, 1);
      g.fillEllipse(56, cy, 68, 50);
      g.fillCircle(94, cy + 6, 18);
      g.fillStyle(ACC, 0.9);
      g.fillEllipse(56, cy - 8, 62, 34);
      g.fillStyle(BELLY, 0.9);
      g.fillEllipse(56, cy + 16, 42, 16);
      g.fillStyle(B, 1);
      g.fillRoundedRect(38, 86, 13, 20, 5);
      g.fillRoundedRect(62, 86, 13, 20, 5);
      g.fillTriangle(18, cy + 6, 4, cy + 16, 24, cy + 18);
      eye(96, cy + 2);
      break;
    }
    case 'rodent': {
      g.fillStyle(B, 1);
      g.fillEllipse(52, cy + 6, 46, 42);
      g.fillCircle(78, 54, 18);
      g.fillTriangle(66, 40, 72, 22, 82, 38);
      g.fillTriangle(80, 38, 88, 22, 94, 42);
      g.fillStyle(BELLY, 0.9);
      g.fillEllipse(50, cy + 14, 28, 22);
      g.fillStyle(B, 1);
      g.fillEllipse(24, cy - 8, 26, 40);
      g.fillRoundedRect(42, 86, 10, 20, 4);
      g.fillRoundedRect(58, 86, 10, 20, 4);
      g.fillStyle(ACC, 1);
      g.fillCircle(92, 68, 9);
      g.fillRect(90, 60, 4, 8);
      eye(82, 50);
      break;
    }
    case 'bear': {
      g.fillStyle(B, 1);
      g.fillEllipse(54, cy + 4, 70, 50);
      g.fillCircle(88, 52, 21);
      g.fillCircle(74, 36, 8);
      g.fillCircle(98, 34, 8);
      g.fillStyle(BELLY, 0.9);
      g.fillEllipse(54, cy + 14, 44, 24);
      g.fillEllipse(92, 58, 18, 14);
      g.fillStyle(B, 1);
      g.fillRoundedRect(38, 86, 14, 22, 6);
      g.fillRoundedRect(62, 86, 14, 22, 6);
      eye(90, 48);
      g.fillStyle(0x1f1a17, 1);
      g.fillCircle(100, 58, 4);
      break;
    }
    case 'fish': {
      g.fillStyle(B, 1);
      g.fillEllipse(58, cy, 62, 40);
      g.fillTriangle(28, cy, 4, cy - 22, 4, cy + 22);
      g.fillTriangle(56, cy - 18, 70, cy - 34, 76, cy - 14);
      g.fillStyle(BELLY, 0.9);
      g.fillEllipse(60, cy + 8, 44, 18);
      g.fillStyle(ACC, 0.9);
      g.fillEllipse(78, cy - 4, 8, 16);
      eye(86, cy - 4);
      break;
    }
  }
  g.generateTexture(key, S, S);
  g.destroy();
}
