import type { QuestDef } from '../types';

export const QUEST_GIVERS: Record<string, { name: string; color: string }> = {
  manny: { name: 'Manny', color: '#8a5a3c' },
  sid: { name: 'Sid', color: '#c9a26b' },
  diego: { name: 'Diego', color: '#d98b3f' },
  scrat: { name: 'Scrat', color: '#9b6b45' },
  ellie: { name: 'Ellie', color: '#c07f52' },
};

export const QUESTS: QuestDef[] = [
  {
    id: 'q_welcome',
    giver: 'manny',
    giverColor: '#8a5a3c',
    title: 'Bienvenue au village',
    text: 'Un village sans mammouths, ce n\'est pas un village. Installe une grotte de glace et accueille ton premier mammouth !',
    unlockLevel: 1,
    objectives: [
      { type: 'placeHabitat', target: 'ice_cave', count: 1, label: 'Placer une Grotte de glace' },
      { type: 'placeAnimal', target: 'mammoth', count: 1, label: 'Accueillir un Mammouth laineux' },
    ],
    rewards: { coins: 120, acorns: 2, xp: 30 },
  },
  {
    id: 'q_first_coins',
    giver: 'sid',
    giverColor: '#c9a26b',
    title: 'Des sous pour Sid',
    text: 'Sid a très faim. Récolte les pièces produites par tes animaux, il promet de ne pas tout dépenser.',
    unlockLevel: 1,
    requires: 'q_welcome',
    objectives: [
      { type: 'collectCoins', count: 100, label: 'Récolter 100 pièces' },
    ],
    rewards: { coins: 150, xp: 25 },
  },
  {
    id: 'q_first_breed',
    giver: 'diego',
    giverColor: '#d98b3f',
    title: 'La relève',
    text: 'Deux animaux dans le même habitat peuvent donner un petit. Montre-moi que tu sais élever une famille.',
    unlockLevel: 2,
    requires: 'q_first_coins',
    objectives: [
      { type: 'breedAnimal', count: 1, label: 'Élever un animal' },
    ],
    rewards: { coins: 200, acorns: 3, xp: 50 },
  },
  {
    id: 'q_expand',
    giver: 'ellie',
    giverColor: '#c07f52',
    title: 'De la place pour tous',
    text: 'Notre village grandit ! Construis un deuxième habitat pour accueillir de nouveaux amis.',
    unlockLevel: 3,
    requires: 'q_first_breed',
    objectives: [
      { type: 'placeHabitat', count: 2, label: 'Avoir 2 habitats' },
      { type: 'placeAnimal', count: 3, label: 'Accueillir 3 animaux' },
    ],
    rewards: { coins: 400, acorns: 4, xp: 80 },
  },
  {
    id: 'q_level_5',
    giver: 'manny',
    giverColor: '#8a5a3c',
    title: 'Chef de village',
    text: 'Atteins le niveau 5 et le village te reconnaîtra comme son chef.',
    unlockLevel: 4,
    requires: 'q_expand',
    objectives: [
      { type: 'reachLevel', target: '5', count: 5, label: 'Atteindre le niveau 5' },
    ],
    rewards: { coins: 700, acorns: 6, xp: 120 },
  },
  {
    id: 'q_savanna',
    giver: 'diego',
    giverColor: '#d98b3f',
    title: 'Les terres dorées',
    text: 'Les félins s\'ennuient sur la banquise. Ouvre une plaine de savane !',
    unlockLevel: 6,
    requires: 'q_level_5',
    objectives: [
      { type: 'placeHabitat', target: 'savanna_plain', count: 1, label: 'Placer une Plaine dorée' },
    ],
    rewards: { coins: 1200, acorns: 8, xp: 200 },
  },
  {
    id: 'q_scrat',
    giver: 'scrat',
    giverColor: '#9b6b45',
    title: 'Le gland disparu',
    text: 'Scrat a encore perdu son gland. Dépense des pièces dans le village, ça le distraira.',
    unlockLevel: 5,
    objectives: [
      { type: 'spendCoins', count: 1500, label: 'Dépenser 1500 pièces' },
    ],
    rewards: { coins: 300, acorns: 5, xp: 120 },
  },
  {
    id: 'q_breeder',
    giver: 'sid',
    giverColor: '#c9a26b',
    title: 'Famille nombreuse',
    text: 'Sid veut organiser une fête : il faut élever 3 nouveaux bébés animaux.',
    unlockLevel: 7,
    requires: 'q_savanna',
    objectives: [
      { type: 'breedAnimal', count: 3, label: 'Élever 3 animaux' },
    ],
    rewards: { coins: 2500, acorns: 12, xp: 350 },
  },
  {
    id: 'q_level_10',
    giver: 'ellie',
    giverColor: '#c07f52',
    title: 'Un village prospère',
    text: 'Le village mérite de s\'agrandir encore. Atteins le niveau 10 !',
    unlockLevel: 8,
    requires: 'q_breeder',
    objectives: [
      { type: 'reachLevel', target: '10', count: 10, label: 'Atteindre le niveau 10' },
      { type: 'placeAnimal', count: 8, label: 'Accueillir 8 animaux' },
    ],
    rewards: { coins: 5000, acorns: 20, xp: 600 },
  },
];

export const QUEST_BY_ID: Record<string, QuestDef> = Object.fromEntries(
  QUESTS.map((q) => [q.id, q]),
);
