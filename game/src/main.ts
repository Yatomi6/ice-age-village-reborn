import Phaser from 'phaser';
import './style.css';
import { loadContentFromUrl } from './core/content';
import { WorldScene } from './game/WorldScene';
import { engine, initSession } from './game/session';
import { GameUI } from './ui/ui';

const uiRoot = document.getElementById('ui')!;

async function boot(): Promise<void> {
  let content;
  try {
    content = await loadContentFromUrl('/');
  } catch (err) {
    uiRoot.innerHTML = `<div class="boot-error"><h1>Ice Age Village: Reborn</h1><p>Impossible de charger le contenu du jeu.</p><pre>${String(
      err instanceof Error ? err.message : err,
    )}</pre></div>`;
    throw err;
  }

  initSession(content);
  new GameUI(uiRoot);

  const config: Phaser.Types.Core.GameConfig = {
    type: Phaser.AUTO,
    parent: 'world',
    backgroundColor: '#dff2fb',
    scale: {
      mode: Phaser.Scale.RESIZE,
      width: window.innerWidth,
      height: window.innerHeight,
    },
    scene: [WorldScene],
    input: { activePointers: 2 },
    render: { antialias: true, roundPixels: false },
  };

  new Phaser.Game(config);

  // The engine singleton is now available.
  window.setInterval(() => engine.save(), 15000);
  window.addEventListener('beforeunload', () => engine.save());
  window.addEventListener('pointerup', () => engine.save());
  engine.save();
}

void boot();
