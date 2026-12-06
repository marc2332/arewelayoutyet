export const benchmarkLibraries = new Map([
  ['taffy', { name: 'Taffy main', feature: null }],
  ['morphorm', { name: 'Morphorm', feature: 'morphorm' }],
  ['morphorm-optimized', { name: 'Morphorm (Optimized)', feature: 'morphorm-optimized' }],
  ['torin', { name: 'Torin', feature: 'torin' }],
  ['torin-optimized', { name: 'Torin (optimized)', feature: 'torin-optimized' }],
  ['yoga', { name: 'Yoga', feature: 'yoga' }],
  ['ui_layout', { name: 'ui_layout', feature: 'ui-layout' }],
  ['clay-layout', { name: 'Clay', feature: 'clay' }],
  ['ply-engine', { name: 'Ply', feature: 'ply' }],
  ['backer', { name: 'Backer', feature: 'backer' }],
  ['cephal', { name: 'Cephal', feature: 'cephal' }],
  ['keru_layout', { name: 'keru_layout', feature: 'keru_layout' }],
  ['hooke', { name: 'hooke', feature: 'hooke' }],
]);

export const defaultLibraries = [...benchmarkLibraries.keys()].filter(library => !library.endsWith('-optimized'));
