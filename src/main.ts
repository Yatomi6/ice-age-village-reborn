import Phaser from 'phaser';
import './style.css';
import { WorldScene } from './game/WorldScene';
import { engine } from './game/session';
import { GameUI } from './ui/ui';

const uiRoot = document.getElementById('ui')!;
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

// Autosave every 15 seconds and when leaving the page
window.setInterval(() => engine.save(), 15000);
window.addEventListener('beforeunload', () => engine.save());
window.addEventListener('pointerup', () => engine.save());

// Autosave once on load to persist offline progress / new state
engine.save();
