import Phaser from 'phaser';
import { HABITAT_BY_ID } from '../core/data/habitats';
import { SPECIES_BY_ID } from '../core/data/species';
import { GRID_W, GRID_H } from '../core/engine';
import { formatNumber } from '../core/rng';
import { engine } from './session';
import { buildTextures, keyHabitat, keySpecies, TILE } from './textures';
import { worldBus } from './worldBridge';

export class WorldScene extends Phaser.Scene {
  private habitatLayer!: Phaser.GameObjects.Container;
  private ghost?: Phaser.GameObjects.Image;
  private placingDefId: string | null = null;
  private dragging = false;
  private dragStart = { x: 0, y: 0, camX: 0, camY: 0 };
  private moved = false;

  constructor() {
    super('World');
  }

  create(): void {
    buildTextures(this);
    this.add.image(0, 0, 'terrain').setOrigin(0, 0).setDepth(0);
    this.habitatLayer = this.add.container(0, 0).setDepth(10);

    this.setupCamera();
    this.setupInput();
    this.rebuildHabitats();

    engine.events.on('changed', () => this.rebuildHabitats());
    worldBus.on('requestPlacement', ({ defId }) => this.beginPlacement(defId));
    worldBus.on('centerOnHabitat', ({ uid }) => {
      const h = engine.state.habitats.find((x) => x.uid === uid);
      if (h) {
        const def = HABITAT_BY_ID[h.defId];
        this.cameras.main.pan(
          (h.x + def.w / 2) * TILE,
          (h.y + def.h / 2) * TILE,
          350,
          'Sine.easeInOut',
        );
      }
    });

    this.time.addEvent({ delay: 500, loop: true, callback: () => this.refreshDynamic() });
  }

  private setupCamera(): void {
    const cam = this.cameras.main;
    cam.setBounds(-200, -150, GRID_W * TILE + 400, GRID_H * TILE + 300);
    const fit = Math.min(this.scale.width / (GRID_W * TILE), this.scale.height / (GRID_H * TILE));
    cam.setZoom(Math.min(1.1, Math.max(0.5, fit * 1.25)));
    cam.centerOn((GRID_W * TILE) / 2, (GRID_H * TILE) / 2);
  }

  private setupInput(): void {
    this.input.on('pointerdown', (pointer: Phaser.Input.Pointer) => {
      if (pointer.rightButtonDown()) {
        this.cancelPlacement();
        return;
      }
      if (this.placingDefId) {
        this.tryPlace(pointer);
        return;
      }
      this.dragging = true;
      this.moved = false;
      this.dragStart = {
        x: pointer.x,
        y: pointer.y,
        camX: this.cameras.main.scrollX,
        camY: this.cameras.main.scrollY,
      };
    });

    this.input.on('pointermove', (pointer: Phaser.Input.Pointer) => {
      if (this.placingDefId) this.updateGhost(pointer);
      if (!this.dragging) return;
      const dx = pointer.x - this.dragStart.x;
      const dy = pointer.y - this.dragStart.y;
      if (Math.abs(dx) + Math.abs(dy) > 6) this.moved = true;
      if (this.moved) {
        const cam = this.cameras.main;
        cam.scrollX = this.dragStart.camX - dx / cam.zoom;
        cam.scrollY = this.dragStart.camY - dy / cam.zoom;
      }
    });

    this.input.on('pointerup', (pointer: Phaser.Input.Pointer) => {
      const wasDragging = this.dragging;
      this.dragging = false;
      if (wasDragging && !this.moved && !this.placingDefId) {
        const world = this.cameras.main.getWorldPoint(pointer.x, pointer.y);
        if (!this.hitTestHabitat(world.x, world.y)) {
          worldBus.emit('selectHabitat', { uid: null });
        }
      }
    });

    this.input.on('wheel', (_p: unknown, _o: unknown, _dx: number, dy: number) => {
      const cam = this.cameras.main;
      const pointer = this.input.activePointer;
      const before = cam.getWorldPoint(pointer.x, pointer.y);
      const zoom = Phaser.Math.Clamp(cam.zoom - dy * 0.0008, 0.35, 1.6);
      cam.setZoom(zoom);
      const after = cam.getWorldPoint(pointer.x, pointer.y);
      cam.scrollX += before.x - after.x;
      cam.scrollY += before.y - after.y;
    });

    this.input.keyboard?.on('keydown-ESC', () => this.cancelPlacement());
  }

  private hitTestHabitat(wx: number, wy: number): boolean {
    for (const h of engine.state.habitats) {
      const def = HABITAT_BY_ID[h.defId];
      if (!def) continue;
      const px = h.x * TILE;
      const py = h.y * TILE;
      if (wx >= px && wx <= px + def.w * TILE && wy >= py && wy <= py + def.h * TILE) return true;
    }
    return false;
  }

  // ---------- placement ----------

  beginPlacement(defId: string): void {
    if (!HABITAT_BY_ID[defId]) return;
    this.cancelPlacement();
    this.placingDefId = defId;
    const def = HABITAT_BY_ID[defId];
    this.ghost = this.add
      .image(0, 0, keyHabitat(defId))
      .setOrigin(0, 0)
      .setAlpha(0.72)
      .setDepth(30);
    this.ghost.setDisplaySize(def.w * TILE, def.h * TILE);
    worldBus.emit('placementModeChanged', { active: true, defId });
    this.updateGhost(this.input.activePointer);
  }

  cancelPlacement(): void {
    if (!this.placingDefId) return;
    this.placingDefId = null;
    this.ghost?.destroy();
    this.ghost = undefined;
    worldBus.emit('placementModeChanged', { active: false });
  }

  private ghostTile(pointer: Phaser.Input.Pointer): { x: number; y: number } {
    const def = HABITAT_BY_ID[this.placingDefId!];
    const world = this.cameras.main.getWorldPoint(pointer.x, pointer.y);
    const tx = Math.floor(world.x / TILE - def.w / 2 + 0.5);
    const ty = Math.floor(world.y / TILE - def.h / 2 + 0.5);
    return { x: tx, y: ty };
  }

  private updateGhost(pointer: Phaser.Input.Pointer): void {
    if (!this.ghost || !this.placingDefId) return;
    const { x, y } = this.ghostTile(pointer);
    this.ghost.setPosition(x * TILE, y * TILE);
    const check = engine.canPlaceHabitat(this.placingDefId, x, y);
    this.ghost.setTint(check.ok ? 0x9dff9d : 0xff8f8f);
    this.ghost.setAlpha(0.78);
  }

  private tryPlace(pointer: Phaser.Input.Pointer): void {
    if (!this.placingDefId) return;
    const defId = this.placingDefId;
    const { x, y } = this.ghostTile(pointer);
    const placed = engine.placeHabitat(defId, x, y);
    if (placed) {
      this.cancelPlacement();
      worldBus.emit('selectHabitat', { uid: placed.uid });
    }
  }

  // ---------- habitat rendering ----------

  private rebuildHabitats(): void {
    this.habitatLayer.removeAll(true);
    for (const h of engine.state.habitats) {
      this.habitatLayer.add(this.buildHabitatView(h.uid));
    }
    this.refreshDynamic();
  }

  private buildHabitatView(uid: string): Phaser.GameObjects.Container {
    const h = engine.state.habitats.find((x) => x.uid === uid)!;
    const def = HABITAT_BY_ID[h.defId];
    const c = this.add.container(h.x * TILE, h.y * TILE);
    const img = this.add.image(0, 0, keyHabitat(h.defId)).setOrigin(0, 0);
    img.setDisplaySize(def.w * TILE, def.h * TILE);
    img.setInteractive({ useHandCursor: true });
    img.on('pointerdown', (_p: Phaser.Input.Pointer, _x: number, _y: number, event: Phaser.Types.Input.EventData) => {
      event.stopPropagation();
      worldBus.emit('selectHabitat', { uid });
    });
    c.add(img);

    // Label
    const label = this.add
      .text(16, 14, def.name, {
        fontFamily: 'system-ui, sans-serif',
        fontSize: '14px',
        fontStyle: 'bold',
        color: '#20435f',
        backgroundColor: 'rgba(255,255,255,0.72)',
        padding: { x: 8, y: 3 },
      })
      .setOrigin(0, 0);
    c.add(label);

    // Animals
    const animals = h.animals;
    const spots = this.animalSpots(def.w * TILE, def.h * TILE, Math.max(animals.length, 1));
    animals.forEach((a, idx) => {
      const sp = SPECIES_BY_ID[a.speciesId];
      if (!sp) return;
      const shadow = this.add.image(spots[idx].x, spots[idx].y + 22, 'shadow').setAlpha(0.5);
      shadow.setDisplaySize(64 * sp.size, 22 * sp.size);
      const spr = this.add
        .image(spots[idx].x, spots[idx].y, keySpecies(a.speciesId))
        .setOrigin(0.5, 0.78)
        .setDisplaySize(112 * sp.size, 112 * sp.size);
      c.add([shadow, spr]);
      this.tweens.add({
        targets: spr,
        y: spots[idx].y - 5,
        duration: 900 + idx * 120,
        yoyo: true,
        repeat: -1,
        ease: 'Sine.easeInOut',
        delay: idx * 180,
      });
    });

    // Pending coins bubble
    const pending = engine.pendingCoins(h);
    const bubble = this.add.container(def.w * TILE - 22, 12);
    const bg = this.add.circle(0, 0, 24, 0xffe08a).setStrokeStyle(3, 0xc98a1f);
    const txt = this.add
      .text(0, 0, formatNumber(pending), {
        fontFamily: 'system-ui, sans-serif',
        fontSize: '13px',
        fontStyle: 'bold',
        color: '#5a3a00',
      })
      .setOrigin(0.5);
    bubble.add([bg, txt]);
    bubble.setData('pendingText', txt);
    bubble.setData('pendingBg', bg);
    bubble.setSize(48, 48);
    bubble.setInteractive(
      new Phaser.Geom.Circle(0, 0, 26),
      Phaser.Geom.Circle.Contains,
    );
    bubble.on('pointerdown', (_p: Phaser.Input.Pointer, _x: number, _y: number, event: Phaser.Types.Input.EventData) => {
      event.stopPropagation();
      engine.collect(uid);
    });
    c.add(bubble);
    c.setData('bubble', bubble);

    // Breeding progress
    const job = engine.breedingFor(uid);
    if (job) {
      const barW = def.w * TILE - 80;
      const barBg = this.add.rectangle(40, def.h * TILE - 24, barW, 10, 0x20435f, 0.35).setOrigin(0, 0.5);
      const barFill = this.add.rectangle(40, def.h * TILE - 24, 0, 10, 0x7fd4ff, 1).setOrigin(0, 0.5);
      barBg.setData('breedBar', true);
      barFill.setData('breedBarFill', true);
      c.add([barBg, barFill]);
      c.setData('breedFill', barFill);
    }
    c.setData('def', def);
    c.setData('uid', uid);
    return c;
  }

  private animalSpots(w: number, h: number, count: number): { x: number; y: number }[] {
    const cols = Math.max(1, Math.ceil(Math.sqrt(count)));
    const rows = Math.max(1, Math.ceil(count / cols));
    const spots: { x: number; y: number }[] = [];
    for (let i = 0; i < count; i++) {
      const col = i % cols;
      const row = Math.floor(i / cols);
      const fx = (col + 0.5) / cols;
      const fy = (row + 0.5) / rows;
      spots.push({
        x: w * (0.28 + fx * 0.48),
        y: h * (0.42 + fy * 0.34),
      });
    }
    return spots;
  }

  private refreshDynamic(): void {
    const now = Date.now();
    for (const c of this.habitatLayer.list as Phaser.GameObjects.Container[]) {
      const uid = c.getData('uid') as string;
      const h = engine.state.habitats.find((x) => x.uid === uid);
      if (!h) continue;
      const bubble = c.getData('bubble') as Phaser.GameObjects.Container | undefined;
      if (bubble) {
        const pending = engine.pendingCoins(h, now);
        const txt = bubble.getData('pendingText') as Phaser.GameObjects.Text;
        const bg = bubble.getData('pendingBg') as Phaser.GameObjects.Arc;
        txt.setText(formatNumber(pending));
        bubble.setAlpha(pending > 0 ? 1 : 0.45);
        bg.setFillStyle(pending > 0 ? 0xffe08a : 0xd6e3ec);
      }
      const fill = c.getData('breedFill') as Phaser.GameObjects.Rectangle | undefined;
      const job = engine.breedingFor(uid);
      if (fill && job) {
        const def = HABITAT_BY_ID[h.defId];
        const ratio = Phaser.Math.Clamp(
          (now - job.startedAt) / Math.max(1, job.endsAt - job.startedAt),
          0,
          1,
        );
        fill.width = (def.w * TILE - 80) * ratio;
      } else if (job) {
        engine.finishBreeding(now);
      }
    }
    engine.tick(now);
  }
}
