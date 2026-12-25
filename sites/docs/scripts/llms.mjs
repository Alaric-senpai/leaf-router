#!/usr/bin/env node
// Generates `llms.txt` (page index) and `llms-full.txt` (every page's
// Markdown) into the built site, following the llms.txt convention:
// https://llmstxt.org/
//
// Runs automatically after `astro build` (see the `build` script in
// package.json). The site URL comes from SITE_URL (the same variable
// astro.config.mjs reads); without it, production-relative paths are
// used so local builds still produce usable files.

import { readdir, readFile, writeFile, mkdir, stat } from 'node:fs/promises';
import { join, relative } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = fileURLToPath(new URL('.', import.meta.url));
const root = join(here, '..');
const docsDir = join(root, 'src/content/docs');
const distDir = join(root, 'dist');
const site = (process.env.SITE_URL || '').replace(/\/$/, '');
const base = (process.env.BASE_PATH || '').replace(/\/$/, '');

const SUMMARY =
  `> Leaf Router is a file-based router for CPUI apps, modelled on the Next.js App Router. ` +
  `Folders under src/routes/ become URLs; a build script generates a typed Route enum, ` +
  `rendering, and navigation. The router is unofficial and not affiliated with the CPUI project.`;

async function collect(dir, prefix = '') {
  const pages = [];
  for (const entry of await readdir(dir, { withFileTypes: true })) {
    const rel = prefix ? `${prefix}/${entry.name}` : entry.name;
    if (entry.isDirectory()) {
      pages.push(...(await collect(join(dir, entry.name), rel)));
    } else if (/\.(md|mdx)$/.test(entry.name)) {
      pages.push(rel);
    }
  }
  return pages;
}

function parseFrontmatter(text) {
  if (!text.startsWith('---')) return { data: {}, body: text };
  const end = text.indexOf('\n---', 3);
  if (end === -1) return { data: {}, body: text };
  const raw = text.slice(3, end);
  const body = text.slice(text.indexOf('\n', end + 1) + 1);
  const data = {};
  for (const line of raw.split('\n')) {
    const m = line.match(/^([A-Za-z0-9_-]+):\s*(.*)$/);
    if (m) data[m[1]] = m[2].replace(/^["']|["']$/g, '').trim();
  }
  return { data, body };
}

function slugFor(rel) {
  const noExt = rel.replace(/\.mdx?$/, '');
  if (noExt === 'index' || noExt.endsWith('/index')) {
    return noExt === 'index' ? '/' : `/${noExt.slice(0, -'/index'.length)}/`;
  }
  return `/${noExt}/`;
}

function urlFor(slug) {
  return site ? `${site}${base}${slug}` : `${base}${slug}`;
}

function stripMdx(body) {
  // Drop imports, JSX blocks, and MDX comments; keep the prose and code.
  return body
    .split('\n')
    .filter((line) => !line.startsWith('import ') && !line.startsWith('export '))
    .join('\n')
    .replace(/\{\/\*[\s\S]*?\*\/\}/g, '')
    .replace(/\n{3,}/g, '\n\n')
    .trim();
}

const files = (await collect(docsDir)).sort();
const pages = [];
for (const rel of files) {
  const text = await readFile(join(docsDir, rel), 'utf8');
  const { data, body } = parseFrontmatter(text);
  const slug = slugFor(rel);
  pages.push({
    title: data.title || slug,
    description: data.description || '',
    url: urlFor(slug),
    slug,
    body: stripMdx(body),
  });
}

// Reading order: landing, start-here, then the sidebar sections in
// directory order, then reference, compatibility, and project pages.
const sectionRank = (slug) => {
  if (slug === '/') return 0;
  if (slug.startsWith('/introduction') || slug.startsWith('/quick-start') || slug.startsWith('/installation')) return 1;
  if (slug.startsWith('/concepts/')) return 2;
  if (slug.startsWith('/guides/')) return 3;
  if (slug.startsWith('/reference/')) return 4;
  if (slug.startsWith('/compatibility/')) return 5;
  if (slug.startsWith('/project/')) return 6;
  return 7;
};
pages.sort((a, b) => sectionRank(a.slug) - sectionRank(b.slug) || a.slug.localeCompare(b.slug));

const index = [
  '# Leaf Router',
  '',
  SUMMARY,
  '',
  '## Docs',
  '',
  ...pages.map((p) => `- [${p.title}](${p.url}): ${p.description}`),
  '',
].join('\n');

const full = [
  '# Leaf Router — llms-full',
  '',
  SUMMARY,
  '',
  ...pages.flatMap((p) => [
    `---`,
    ``,
    `# ${p.title}`,
    ``,
    `Source: ${p.url}`,
    ``,
    p.body,
    ``,
  ]),
].join('\n');

await mkdir(distDir, { recursive: true });
await writeFile(join(distDir, 'llms.txt'), index);
await writeFile(join(distDir, 'llms-full.txt'), full);
console.log(`llms: wrote llms.txt and llms-full.txt (${pages.length} pages)`);
