import { existsSync } from 'node:fs';
import { Resvg } from '@resvg/resvg-js';
import type { Word } from './material.ts';

const FAMILY = 'Avenir Next';
const FONT_FILE = process.env.CARD_FONT || '/System/Library/Fonts/Avenir Next.ttc';
const FONT = existsSync(FONT_FILE)
  ? { defaultFontFamily: FAMILY, fontFiles: [FONT_FILE], loadSystemFonts: false }
  : { loadSystemFonts: true };
const LEFT = 64;
const TEXT_WIDTH = 560;
const LOOK = { from: '#12345F', to: '#0A1020', glow: '#6CC4FF', ink: '#A9DDFF' };
const DOTS = [
  [622, 210, 3],
  [664, 392, 4],
  [706, 92, 3],
  [822, 62, 2],
  [946, 98, 4],
  [1000, 226, 3],
  [986, 372, 5],
] as const;

type Style = { size: number; weight: number; fill: string };

function safeXml(text: string): string {
  return text.replace(/[<>&"]/g, (sign) => `&#${sign.charCodeAt(0)};`);
}

function textAt(text: string, x: number, y: number, { size, weight, fill }: Style): string {
  return `<text x="${x}" y="${y}" font-family="${FAMILY}" font-size="${size}" font-weight="${weight}" fill="${fill}">${safeXml(text)}</text>`;
}

function widthOf(text: string, style: Style): number {
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="4000" height="200">${textAt(text, 0, 100, style)}</svg>`;
  return new Resvg(svg, { font: FONT }).getBBox()?.width ?? 0;
}

function wrap(text: string, style: Style, limit: number): string[] {
  const lines: string[] = [];
  for (const word of text.split(/\s+/).filter(Boolean)) {
    const last = lines.at(-1);
    if (last !== undefined && widthOf(`${last} ${word}`, style) <= TEXT_WIDTH) {
      lines[lines.length - 1] = `${last} ${word}`;
    } else lines.push(word);
  }
  if (lines.length <= limit) return lines;
  return [...lines.slice(0, limit - 1), `${lines[limit - 1]}…`];
}

function paragraph(text: string, y: number, style: Style, limit: number) {
  const lines = wrap(text, style, limit);
  const step = Math.round(style.size * 1.34);
  return {
    svg: lines.map((line, index) => textAt(line, LEFT, y + index * step, style)).join(''),
    end: y + lines.length * step,
  };
}

function title(word: string, fill: string) {
  let style: Style = { size: 68, weight: 700, fill };
  while (style.size > 40 && widthOf(word, style) > TEXT_WIDTH) {
    style = { ...style, size: style.size - 4 };
  }
  return paragraph(word, 158, style, 2);
}

const DOTS_SVG = DOTS.map(
  ([x, y, size]) => `<circle cx="${x}" cy="${y}" r="${size}" fill="${LOOK.glow}" opacity="0.7"/>`,
).join('');

const EVA = `<g transform="translate(692 176) scale(1.9)">
  <g transform="translate(57 3)"><rect x="-1.4" y="-12" width="2.8" height="15" rx="1.4" fill="#5DB97E"/><path d="M0.4 -18A20 12 0 0 1 20.4 -6A20 12 0 0 1 0.4 -18Z" fill="#8ADBA6"/><path d="M-0.4 -12A15 9 0 0 0 -15.4 -3A15 9 0 0 0 -0.4 -12Z" fill="#5DB97E"/></g>
  <path d="M0 52.2A57 52.2 0 0 1 57 0A57 52.2 0 0 1 114 52.2A52.44 37.8 0 0 1 61.56 90H52.44A52.44 37.8 0 0 1 0 52.2Z" fill="url(#eva)"/>
  <ellipse cx="22.8" cy="55" rx="7.5" ry="3.75" fill="#FF8CAF" opacity="0.5"/><ellipse cx="91.2" cy="55" rx="7.5" ry="3.75" fill="#FF8CAF" opacity="0.5"/>
  <ellipse cx="39.9" cy="39.6" rx="6" ry="7.25" fill="#22304F"/><ellipse cx="74.1" cy="39.6" rx="6" ry="7.25" fill="#22304F"/>
  <path d="M50.3 54.6A6.7 6.7 0 0 0 63.7 54.6" fill="none" stroke="#22304F" stroke-width="2.6" stroke-linecap="round"/></g>`;

export function wordCard(word: Word, side: 'front' | 'back'): Buffer {
  const name = title(word.word, '#F7FAFF');
  const isBack = side === 'back';
  const translation = paragraph(
    isBack ? word.translation : '',
    name.end + 2,
    { size: 34, weight: 600, fill: LOOK.ink },
    1,
  );
  const meaning = paragraph(
    isBack ? word.meaning : '',
    translation.end + 14,
    { size: 25, weight: 500, fill: '#C9D3E2' },
    3,
  );
  const divider = Math.max(meaning.end - 8, 276);
  const example = paragraph(
    word.example && `“${word.example}”`,
    divider + 48,
    { size: 27, weight: 500, fill: '#EEF3FA' },
    isBack ? 3 : 4,
  );
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="1040" height="560" viewBox="0 0 1040 560">
  <defs>
    <linearGradient id="bg" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="${LOOK.from}"/><stop offset="1" stop-color="${LOOK.to}"/></linearGradient>
    <radialGradient id="glow"><stop offset="0" stop-color="${LOOK.glow}" stop-opacity="0.5"/><stop offset="1" stop-color="${LOOK.glow}" stop-opacity="0"/></radialGradient>
    <linearGradient id="glass" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#FFFFFF" stop-opacity="0.26"/><stop offset="1" stop-color="#FFFFFF" stop-opacity="0.05"/></linearGradient>
    <radialGradient id="eva" cx="0.45" cy="0.3" r="0.9"><stop offset="0" stop-color="#FFFFFF"/><stop offset="0.5" stop-color="#F2FAFF"/><stop offset="1" stop-color="#C2E2FB"/></radialGradient>
    <clipPath id="card"><rect width="1040" height="560" rx="44"/></clipPath>
  </defs>
  <g clip-path="url(#card)">
    <rect width="1040" height="560" fill="url(#bg)"/>
    <circle cx="800" cy="262" r="330" fill="url(#glow)"/>
    <circle cx="60" cy="600" r="260" fill="url(#glow)" opacity="0.35"/>
    ${DOTS_SVG}
    <circle cx="800" cy="262" r="146" fill="url(#glass)" stroke="#FFFFFF" stroke-opacity="0.3" stroke-width="2"/>
    ${textAt(word.kind.toUpperCase(), LEFT, 82, { size: 19, weight: 700, fill: LOOK.glow })}
    ${name.svg}${translation.svg}${meaning.svg}
    ${word.example && `<rect x="${LEFT}" y="${divider}" width="56" height="4" rx="2" fill="${LOOK.glow}"/>`}
    ${example.svg}
    ${EVA}
    <rect x="1" y="1" width="1038" height="558" rx="43" fill="none" stroke="#FFFFFF" stroke-opacity="0.16" stroke-width="2"/>
  </g></svg>`;
  return new Resvg(svg, { font: FONT }).render().asPng();
}
