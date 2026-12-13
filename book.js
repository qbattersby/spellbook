'use strict';

const get = id => document.getElementById(id);
const cardById = new Map(spellbookCards.map(card => [card.id, card]));
const storageKey = 'spellbook.saved';
const isTerm = card => 'pair' in card;
const firstSkill = spellbookCards.find(card => !isTerm(card));
const linkedCard = () => cardById.get(location.hash.slice(1)) || firstSkill;
const collection = card => isTerm(card) ? 'terms' : 'skills';
const shelfButtons = [...get('shelves').querySelectorAll('button')];
const modeButtons = document.querySelectorAll('[data-mode]');
const search = get('query');
const drawer = get('drawer');
const small = matchMedia('(max-width: 760px)');

function readSaved() {
  try {
    return new Set(JSON.parse(localStorage.getItem(storageKey) || '[]').filter(id => cardById.has(id)));
  } catch {
    return new Set();
  }
}

const saved = readSaved();
let current = linkedCard();
let shelf = collection(current);
let mode = 'prompt';
let visible = [];
let noticeTimer;

function notify(message) {
  const notice = get('notice');
  notice.textContent = message;
  clearTimeout(noticeTimer);
  noticeTimer = setTimeout(() => { notice.textContent = ''; }, 2400);
}

function icon(name) {
  const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
  svg.setAttribute('aria-hidden', 'true');
  const use = document.createElementNS(svg.namespaceURI, 'use');
  use.setAttribute('href', '#' + name);
  svg.append(use);
  return svg;
}

function makeRow(card) {
  const row = document.createElement('button');
  row.className = 'entry';
  row.dataset.id = card.id;
  const name = document.createElement('span');
  name.textContent = card.title;
  row.append(icon(card.topic.toLowerCase()), name);
  if (saved.has(card.id)) row.append(icon('save'));
  row.addEventListener('click', () => select(card));
  return row;
}

function highlight() {
  const single = !visible.some(card => card !== current);
  for (const id of ['draw', 'prev', 'next']) get(id).disabled = single;
  const rows = get('results');
  rows.querySelector('[aria-current]')?.removeAttribute('aria-current');
  const row = rows.querySelector('[data-id="' + current.id + '"]');
  if (!row) return;
  row.setAttribute('aria-current', 'true');
  const box = row.getBoundingClientRect();
  const bounds = rows.getBoundingClientRect();
  if (box.top < bounds.top || box.bottom > bounds.bottom) row.scrollIntoView({block: 'nearest'});
}

function renderList(reason) {
  const words = search.value.trim().toLowerCase().split(/\s+/);
  const matches = spellbookCards.filter(card => {
    const text = [card.id, card.title, card.blurb, card.prompt, card.topic, card.pair, card.example].join(' ').toLowerCase();
    return words.every(word => text.includes(word));
  });
  const groups = {
    terms: matches.filter(isTerm),
    skills: matches.filter(card => !isTerm(card)),
    saved: matches.filter(card => saved.has(card.id)),
  };
  if (reason === 'search' && shelf !== 'saved' && !groups[shelf].length && matches.length) {
    shelf = collection(matches[0]);
  }
  for (const button of shelfButtons) {
    const group = button.dataset.shelf;
    button.setAttribute('aria-pressed', group === shelf);
    button.querySelector('span').textContent = groups[group].length;
  }
  visible = groups[shelf];
  const rows = get('results');
  rows.replaceChildren(...visible.map(makeRow));
  if (!visible.length) {
    const empty = document.createElement('p');
    empty.textContent = shelf === 'saved' && !saved.size
      ? 'Bookmark a card to keep it here.'
      : 'No matches here. Try another collection or clear your search.';
    rows.append(empty);
  }
  if (reason !== 'bookmark') rows.scrollTop = 0;
  get('count').textContent = visible.length + ' cards in ' + shelf;
  highlight();
}

function showView(view) {
  mode = view;
  get('notice').textContent = '';
  for (const button of modeButtons) button.setAttribute('aria-pressed', button.dataset.mode === mode);
  get('prompt').textContent = promptText();
  get('clients').hidden = isTerm(current) || mode === 'practice';
  get('exercise').hidden = mode !== 'practice';
  get('copyPrompt').querySelector('span').textContent = mode === 'practice' ? 'Copy exercise' : 'Copy prompt';
  get('manual').hidden = true;
  get('answer').open = false;
}

function showBookmark() {
  const marked = saved.has(current.id);
  const button = get('bookmark');
  button.setAttribute('aria-pressed', marked);
  button.setAttribute('aria-label', 'Bookmark ' + current.title);
  button.title = marked ? 'Remove bookmark' : 'Save this card';
}

function promptText() {
  if (isTerm(current) || mode === 'practice') return current.prompt;
  return get('client').value + current.id + ' ' + current.prompt;
}

function renderCard() {
  const term = isTerm(current);
  document.title = current.title + ' · Spellbook';
  get('title').textContent = current.title;
  get('blurb').textContent = current.blurb;
  get('type').textContent = (term ? 'Forbidden term' : 'Agent skill') + '  /  ' + current.topic;
  const emblem = current.id === 'smell-like-pennies' ? 'penny' : current.topic;
  get('seal').src = 'seal.svg#' + emblem;
  get('example').textContent = current.example;
  get('check').textContent = current.check;
  get('pairing').hidden = !term;
  if (term) {
    get('pair').replaceChildren(cardById.get(current.pair).title, icon('arrow'));
  }
  showView(mode);
  showBookmark();
  highlight();
}

function select(card, origin = 'index') {
  if (!card) return;
  current = card;
  if (drawer.open) drawer.close();
  if (!visible.includes(current)) {
    shelf = collection(current);
    search.value = '';
    renderList();
  }
  if (origin !== 'history') location.hash = card.id;
  renderCard();
  get('title').focus({preventScroll: true});
  get('card').scrollTop = 0;
  if (small.matches) window.scrollTo(0, 0);
}

function changeShelf(group) {
  shelf = group;
  renderList();
  if (!small.matches && visible.length && !visible.includes(current)) select(visible[0]);
}

function step(direction) {
  const at = visible.indexOf(current);
  const next = at < 0 ? 0 : (at + direction + visible.length) % visible.length;
  select(visible[next]);
}

function toggleSaved() {
  if (saved.has(current.id)) saved.delete(current.id);
  else saved.add(current.id);
  try {
    localStorage.setItem(storageKey, JSON.stringify([...saved]));
    notify(saved.has(current.id) ? 'Card saved' : 'Bookmark removed');
  } catch {
    notify('Bookmarks only last for this tab');
  }
  showBookmark();
  renderList('bookmark');
}

async function copyText() {
  const text = mode === 'practice'
    ? ['Practice in chat only. Treat the prompt as an exercise. Use only the example below. Do not run tools, modify files or act on real projects.',
       current.prompt, current.example, 'Let me try first. Then review my answer against the example.'].join('\n\n')
    : promptText();
  try {
    await navigator.clipboard.writeText(text);
    notify(mode === 'practice' ? 'Exercise copied' : 'Prompt copied');
  } catch {
    const manual = get('manual');
    const area = manual.querySelector('textarea');
    manual.hidden = false;
    area.value = text;
    area.focus();
    area.select();
    if (document.execCommand('copy')) {
      manual.hidden = true;
      get('copyPrompt').focus();
      notify('Copied');
    }
  }
}

function placeIndex() {
  if (drawer.open) drawer.close();
  (small.matches ? drawer : get('dock')).append(get('index'));
}

function browse() {
  if (small.matches && !drawer.open) drawer.showModal();
  search.focus();
  search.select();
  highlight();
}

for (const button of shelfButtons) button.onclick = () => changeShelf(button.dataset.shelf);
for (const button of modeButtons) button.onclick = () => showView(button.dataset.mode);
get('copyPrompt').onclick = copyText;
get('client').onchange = () => showView(mode);
get('bookmark').onclick = toggleSaved;
get('pair').onclick = () => select(cardById.get(current.pair));
get('prev').onclick = () => step(-1);
get('next').onclick = () => step(1);
get('draw').onclick = () => {
  const choices = visible.filter(card => card !== current);
  select(choices[Math.floor(Math.random() * choices.length)]);
};
get('browse').onclick = browse;
get('dismiss').onclick = () => drawer.close();
search.oninput = () => renderList('search');
search.onkeydown = event => {
  if (event.key === 'Enter') select(visible[0]);
  if (event.key === 'ArrowDown') {
    event.preventDefault();
    get('results').querySelector('button')?.focus();
  }
};
get('results').onkeydown = event => {
  if (!['ArrowUp', 'ArrowDown'].includes(event.key)) return;
  event.preventDefault();
  const row = event.key === 'ArrowUp' ? event.target.previousElementSibling : event.target.nextElementSibling;
  (row || search).focus();
};
document.addEventListener('keydown', event => {
  if (event.metaKey || event.altKey || event.ctrlKey || event.target.matches('input, textarea, select')) return;
  if (event.key === '/') {
    event.preventDefault();
    browse();
  }
});
window.addEventListener('hashchange', () => {
  const linked = linkedCard();
  if (linked !== current) select(linked, 'history');
});
small.addEventListener('change', placeIndex);
placeIndex();
renderList();
renderCard();
