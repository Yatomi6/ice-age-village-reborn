import { BIOMES, HABITATS, HABITAT_BY_ID } from '../core/data/habitats';
import { SPECIES_BY_BIOME, SPECIES_BY_ID } from '../core/data/species';
import { QUEST_GIVERS } from '../core/data/quests';
import { formatDuration, formatNumber } from '../core/rng';
import type { HabitatDef } from '../core/types';
import { engine } from '../game/session';
import { worldBus } from '../game/worldBridge';

type PanelKind = 'shop' | 'quests' | 'habitat' | null;

function el<K extends keyof HTMLElementTagNameMap>(
  tag: K,
  cls = '',
  text?: string,
): HTMLElementTagNameMap[K] {
  const node = document.createElement(tag);
  if (cls) node.className = cls;
  if (text !== undefined) node.textContent = text;
  return node;
}

export class GameUI {
  private root: HTMLElement;
  private hud!: HTMLElement;
  private panel!: HTMLElement;
  private toasts!: HTMLElement;
  private banner!: HTMLElement;
  private panelKind: PanelKind = null;
  private selectedHabitat: string | null = null;
  private breedPick: Record<string, string | undefined> = {};

  constructor(root: HTMLElement) {
    this.root = root;
    this.mount();
    this.bindEvents();
    this.renderHud();
    // Live countdowns for breeding / stored income
    window.setInterval(() => {
      if (this.panelKind) this.renderPanel();
    }, 1000);
  }

  private mount(): void {
    this.root.innerHTML = '';
    const top = el('div', 'hud');
    this.hud = el('div', 'hud-inner');
    top.appendChild(this.hud);
    this.root.appendChild(top);

    const dock = el('div', 'dock');
    dock.appendChild(this.button('🛖 Boutique', () => this.openPanel('shop')));
    dock.appendChild(this.button('📜 Quêtes', () => this.openPanel('quests')));
    dock.appendChild(this.button('🏠 Village', () => worldBus.emit('selectHabitat', { uid: null })));
    this.root.appendChild(dock);

    this.banner = el('div', 'banner hidden');
    this.root.appendChild(this.banner);

    this.panel = el('div', 'panel hidden');
    this.root.appendChild(this.panel);

    this.toasts = el('div', 'toasts');
    this.root.appendChild(this.toasts);

    const help = el('div', 'hint', 'Glissez pour déplacer · Molette pour zoomer');
    this.root.appendChild(help);
  }

  private button(label: string, onClick: () => void): HTMLButtonElement {
    const b = el('button', 'btn', label);
    b.type = 'button';
    b.addEventListener('click', onClick);
    return b;
  }

  private bindEvents(): void {
    engine.events.on('changed', () => {
      this.renderHud();
      this.renderPanel();
      if (this.selectedHabitat && !engine.state.habitats.some((h) => h.uid === this.selectedHabitat)) {
        this.selectedHabitat = null;
      }
    });
    engine.events.on('toast', (t) => this.showToast(t.text, t.icon, t.kind));
    engine.events.on('levelUp', ({ level }) => this.showToast(`Niveau ${level} !`, '⭐', 'good'));

    worldBus.on('selectHabitat', ({ uid }) => {
      this.selectedHabitat = uid;
      if (uid) this.openPanel('habitat');
      else if (this.panelKind === 'habitat') this.closePanel();
    });
    worldBus.on('placementModeChanged', ({ active, defId }) => {
      if (active) {
        const def = defId ? HABITAT_BY_ID[defId] : undefined;
        this.banner.textContent = `Placement : ${def?.name ?? ''} — cliquez sur la carte (Échap pour annuler)`;
        this.banner.classList.remove('hidden');
        this.closePanel();
      } else {
        this.banner.classList.add('hidden');
      }
    });
  }

  // ---------- HUD ----------

  private renderHud(): void {
    const s = engine.state;
    const xp = engine.xpToNext();
    this.hud.innerHTML = '';

    const levelBox = el('div', 'hud-block level');
    levelBox.appendChild(el('div', 'lvl-badge', String(s.level)));
    const xpWrap = el('div', 'xp-wrap');
    xpWrap.appendChild(el('div', 'village-name', s.playerName));
    const bar = el('div', 'xp-bar');
    const fill = el('div', 'xp-fill');
    fill.style.width = `${Math.round(xp.ratio * 100)}%`;
    bar.appendChild(fill);
    xpWrap.appendChild(bar);
    xpWrap.appendChild(el('div', 'xp-text', `${xp.current} / ${xp.needed} XP`));
    levelBox.appendChild(xpWrap);
    this.hud.appendChild(levelBox);

    const res = el('div', 'hud-block resources');
    res.appendChild(this.pill('🪙', formatNumber(s.coins), 'coins'));
    res.appendChild(this.pill('🌰', formatNumber(s.acorns), 'acorns'));
    res.appendChild(this.pill('🐾', `${engine.totalAnimals()}`, 'animals'));
    this.hud.appendChild(res);
  }

  private pill(icon: string, value: string, kind: string): HTMLElement {
    const p = el('div', `pill ${kind}`);
    p.appendChild(el('span', 'pill-icon', icon));
    p.appendChild(el('span', 'pill-value', value));
    return p;
  }

  // ---------- panels ----------

  openPanel(kind: PanelKind): void {
    if (this.panelKind === kind) {
      this.closePanel();
      return;
    }
    this.panelKind = kind;
    this.renderPanel();
  }

  closePanel(): void {
    this.panelKind = null;
    this.panel.classList.add('hidden');
    this.panel.innerHTML = '';
  }

  private renderPanel(): void {
    if (!this.panelKind) return;
    this.panel.classList.remove('hidden');
    this.panel.innerHTML = '';
    const header = el('div', 'panel-header');
    const titles: Record<string, string> = { shop: 'Boutique', quests: 'Quêtes', habitat: 'Habitat' };
    header.appendChild(el('h2', '', titles[this.panelKind]));
    const close = el('button', 'close-btn', '✕');
    close.type = 'button';
    close.addEventListener('click', () => this.closePanel());
    header.appendChild(close);
    this.panel.appendChild(header);

    const body = el('div', 'panel-body');
    if (this.panelKind === 'shop') this.renderShop(body);
    else if (this.panelKind === 'quests') this.renderQuests(body);
    else this.renderHabitat(body);
    this.panel.appendChild(body);
  }

  private renderShop(body: HTMLElement): void {
    body.appendChild(el('p', 'panel-sub', 'Construisez des habitats pour accueillir de nouvelles espèces.'));
    for (const def of HABITATS) {
      body.appendChild(this.shopCard(def));
    }
  }

  private shopCard(def: HabitatDef): HTMLElement {
    const s = engine.state;
    const locked = def.unlockLevel > s.level;
    const affordable = engine.canAfford(def.cost);
    const card = el('div', `card shop-card${locked ? ' locked' : ''}`);
    const left = el('div', 'card-main');
    left.appendChild(el('div', 'card-title', def.name));
    left.appendChild(el('div', 'card-meta', `${BIOMES[def.biome].name} · ${def.w}×${def.h} · ${def.capacity} places`));
    left.appendChild(el('div', 'card-desc', def.desc));
    card.appendChild(left);

    const right = el('div', 'card-side');
    const costText = [
      def.cost.coins ? `🪙 ${formatNumber(def.cost.coins)}` : '',
      def.cost.acorns ? `🌰 ${def.cost.acorns}` : '',
    ]
      .filter(Boolean)
      .join('  ');
    if (locked) right.appendChild(el('div', 'lock-text', `🔒 Niveau ${def.unlockLevel}`));
    else right.appendChild(el('div', `cost${affordable ? '' : ' poor'}`, costText || 'Gratuit'));

    const btn = el('button', 'btn small', locked ? 'Verrouillé' : 'Construire');
    btn.type = 'button';
    btn.disabled = locked || !affordable;
    btn.addEventListener('click', () => {
      this.closePanel();
      worldBus.emit('requestPlacement', { defId: def.id });
    });
    right.appendChild(btn);
    card.appendChild(right);
    return card;
  }

  private renderQuests(body: HTMLElement): void {
    const quests = engine.activeQuests();
    if (quests.length === 0) {
      body.appendChild(el('p', 'panel-sub', 'Aucune quête disponible pour le moment. Continuez à développer votre village !'));
      return;
    }
    for (const q of quests) {
      const giver = QUEST_GIVERS[q.def.giver];
      const card = el('div', `card quest-card${q.ready ? ' ready' : ''}`);
      const head = el('div', 'quest-head');
      const avatar = el('div', 'avatar', (giver?.name ?? '?').slice(0, 1));
      avatar.style.background = q.def.giverColor;
      head.appendChild(avatar);
      head.appendChild(el('div', 'card-title', `${giver?.name ?? q.def.giver} — ${q.def.title}`));
      card.appendChild(head);
      card.appendChild(el('div', 'card-desc', q.def.text));
      const list = el('div', 'objectives');
      for (const o of q.objectives) {
        const row = el('div', `objective${o.done ? ' done' : ''}`);
        row.appendChild(el('span', 'obj-label', `${o.done ? '✔' : '•'} ${o.label}`));
        row.appendChild(el('span', 'obj-count', `${o.current}/${o.target}`));
        list.appendChild(row);
      }
      card.appendChild(list);
      const footer = el('div', 'card-foot');
      const rewards = q.def.rewards;
      footer.appendChild(
        el(
          'span',
          'rewards',
          [rewards.coins ? `🪙 ${rewards.coins}` : '', rewards.acorns ? `🌰 ${rewards.acorns}` : '', `⭐ ${rewards.xp} XP`]
            .filter(Boolean)
            .join('  '),
        ),
      );
      const btn = el('button', 'btn small', q.ready ? 'Réclamer' : 'En cours');
      btn.type = 'button';
      btn.disabled = !q.ready;
      btn.addEventListener('click', () => engine.claimQuest(q.def.id));
      footer.appendChild(btn);
      card.appendChild(footer);
      body.appendChild(card);
    }
  }

  private renderHabitat(body: HTMLElement): void {
    const h = engine.state.habitats.find((x) => x.uid === this.selectedHabitat);
    if (!h) {
      body.appendChild(el('p', 'panel-sub', 'Sélectionnez un habitat sur la carte.'));
      return;
    }
    const def = HABITAT_BY_ID[h.defId];
    const pending = engine.pendingCoins(h);
    const info = el('div', 'hab-info');
    info.appendChild(el('div', 'card-title', def.name));
    info.appendChild(el('div', 'card-meta', `${BIOMES[def.biome].name} · ${h.animals.length}/${def.capacity} animaux`));
    info.appendChild(el('div', 'card-meta', `Production : ${engine.habitatIncomePerMin(h).toFixed(1)} 🪙/min`));
    body.appendChild(info);

    const collectBtn = el('button', 'btn wide', `Récolter ${formatNumber(pending)} 🪙`);
    collectBtn.type = 'button';
    collectBtn.disabled = pending <= 0;
    collectBtn.addEventListener('click', () => engine.collect(h.uid));
    body.appendChild(collectBtn);

    // Animals list
    body.appendChild(el('h3', 'section-title', 'Animaux'));
    if (h.animals.length === 0) body.appendChild(el('p', 'panel-sub', 'Aucun animal pour le moment.'));
    const chips = el('div', 'chips');
    for (const a of h.animals) {
      const sp = SPECIES_BY_ID[a.speciesId];
      if (!sp) continue;
      const chip = el('span', 'chip', `${sp.name}`);
      chips.appendChild(chip);
    }
    body.appendChild(chips);

    // Adopt
    body.appendChild(el('h3', 'section-title', 'Accueillir'));
    const adoptList = el('div', 'list');
    for (const sp of SPECIES_BY_BIOME[def.biome] ?? []) {
      const unlocked = engine.speciesUnlocked(sp.id);
      const check = engine.canAdopt(h.uid, sp.id);
      const row = el('div', 'row');
      row.appendChild(el('div', 'row-main', `${sp.name} · ${sp.incomePerMin.toFixed(1)} 🪙/min`));
      const btn = el('button', 'btn small', unlocked ? 'Adopter' : `Niv. ${sp.unlockLevel}`);
      btn.type = 'button';
      btn.disabled = !check.ok;
      btn.addEventListener('click', () => engine.adoptAnimal(h.uid, sp.id));
      row.appendChild(btn);
      adoptList.appendChild(row);
    }
    body.appendChild(adoptList);

    // Breeding
    body.appendChild(el('h3', 'section-title', 'Élevage'));
    const job = engine.breedingFor(h.uid);
    if (job) {
      const sp = SPECIES_BY_ID[job.speciesId];
      const box = el('div', 'breed-box');
      const remaining = Math.max(0, (job.endsAt - Date.now()) / 1000);
      box.appendChild(el('div', 'row-main', `🐣 ${sp?.name ?? ''} — ${formatDuration(remaining)}`));
      const cost = engine.accelerateCost(job);
      const acc = el('button', 'btn small', `Accélérer (🌰 ${cost})`);
      acc.type = 'button';
      acc.disabled = engine.state.acorns < cost;
      acc.addEventListener('click', () => engine.accelerateBreeding(job.id));
      box.appendChild(acc);
      body.appendChild(box);
    } else if (h.animals.length < 2) {
      body.appendChild(el('p', 'panel-sub', 'Il faut au moins 2 animaux dans cet habitat pour élever.'));
    } else if (h.animals.length >= def.capacity) {
      body.appendChild(el('p', 'panel-sub', 'Habitat plein : agrandissez le village pour élever.'));
    } else {
      const options = (SPECIES_BY_BIOME[def.biome] ?? []).filter((sp) => engine.speciesUnlocked(sp.id));
      const select = el('select', 'select');
      for (const sp of options) {
        const opt = el('option', '', `${sp.name} (${formatDuration(sp.breedTimeSec)})`);
        opt.value = sp.id;
        select.appendChild(opt);
      }
      if (this.breedPick[h.uid] && options.some((o) => o.id === this.breedPick[h.uid])) {
        select.value = this.breedPick[h.uid]!;
      }
      select.addEventListener('change', () => (this.breedPick[h.uid] = select.value));
      const breedBtn = el('button', 'btn small', 'Élever');
      breedBtn.type = 'button';
      breedBtn.addEventListener('click', () => engine.startBreeding(h.uid, select.value));
      const row = el('div', 'row');
      row.appendChild(select);
      row.appendChild(breedBtn);
      body.appendChild(row);
    }

    const focus = el('button', 'btn ghost small', 'Centrer la caméra');
    focus.type = 'button';
    focus.addEventListener('click', () => worldBus.emit('centerOnHabitat', { uid: h.uid }));
    body.appendChild(focus);

  }

  showToast(text: string, icon = '', kind: 'info' | 'good' | 'warn' = 'info'): void {
    const t = el('div', `toast ${kind}`);
    t.textContent = `${icon ? icon + ' ' : ''}${text}`;
    this.toasts.appendChild(t);
    setTimeout(() => {
      t.classList.add('out');
      setTimeout(() => t.remove(), 320);
    }, 2600);
  }
}
