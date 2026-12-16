// @ts-check
import { defineConfig } from 'astro/config';
import starlight from '@astrojs/starlight';
import starlightLinksValidator from 'starlight-links-validator';

// Names mirror src/site.config.ts; `cargo xtask rename` updates both.
const title = 'Leaf Router';

// https://astro.build/config
export default defineConfig({
	site: process.env.SITE_URL || undefined,
	base: process.env.BASE_PATH || undefined,
	integrations: [
		starlight({
			title,
			description: 'A file-based router for CPUI apps, modelled on the Next.js App Router.',
			// No social links are configured. Do not point at the CPUI upstream
			// repository — that would imply affiliation.
			editLink: { baseUrl: undefined },
			lastUpdated: true,
			plugins: [starlightLinksValidator()],
			expressiveCode: {
				themes: ['github-dark', 'github-light'],
			},
			sidebar: [
				{
					label: 'Start here',
					items: [
						{ label: 'Introduction', slug: 'introduction' },
						{ label: 'Quick start', slug: 'quick-start' },
						{ label: 'Installation', slug: 'installation' },
					],
				},
				{
					label: 'Concepts',
					items: [
						{ label: 'File-based routing', slug: 'concepts/file-based-routing' },
						{ label: 'Dynamic and catch-all', slug: 'concepts/dynamic-and-catch-all' },
						{ label: 'Layouts', slug: 'concepts/layouts' },
						{ label: 'Navigation', slug: 'concepts/navigation' },
						{ label: 'Search params', slug: 'concepts/search-params' },
						{ label: 'Hooks', slug: 'concepts/hooks' },
						{ label: 'State', slug: 'concepts/state' },
						{ label: 'Guards and redirects', slug: 'concepts/guards-and-redirects' },
						{ label: 'Scroll restoration', slug: 'concepts/scroll-restoration' },
						{ label: 'Multiple windows', slug: 'concepts/multiple-windows' },
						{ label: 'The immediate-mode model', slug: 'concepts/immediate-mode' },
						{ label: 'Performance', slug: 'concepts/performance' },
						{ label: 'Security', slug: 'concepts/security' },
					],
				},
				{
					label: 'Guides',
					items: [
						{ label: 'Migrating a hand-written enum router', slug: 'guides/migrating-enum-router' },
						{ label: 'A sidebar + content app', slug: 'guides/sidebar-app' },
						{ label: 'Tabs and sub-navigation inside a page', slug: 'guides/tabs-sub-navigation' },
						{ label: 'Passing an initial path', slug: 'guides/initial-path' },
						{ label: 'Persisting history between runs', slug: 'guides/persisting-history' },
						{ label: 'Titles, i18n and theming', slug: 'guides/titles-i18n-theming' },
						{ label: 'Testing navigation with Offscreen', slug: 'guides/testing-offscreen' },
						{ label: 'Packaging and release notes', slug: 'guides/packaging' },
					],
				},
				{
					label: 'Reference',
					items: [
						{ label: 'Overview', slug: 'reference' },
						{ label: 'Route file conventions', slug: 'reference/route-file-conventions' },
						{ label: 'Generated code', slug: 'reference/generated-code' },
						{ label: 'Core API', slug: 'reference/core-api' },
						{ label: 'CPUI adapter', slug: 'reference/cpui-adapter' },
						{ label: 'Hooks reference', slug: 'reference/hooks-reference' },
						{ label: 'Link widget', slug: 'reference/link-widget' },
						{ label: 'Build crate', slug: 'reference/build-crate' },
						{ label: 'CLI', slug: 'reference/cli' },
						{ label: 'Configuration', slug: 'reference/configuration' },
						{ label: 'Errors and diagnostics', slug: 'reference/errors-and-diagnostics' },
						{ label: 'Cargo features', slug: 'reference/cargo-features' },
						{ label: 'Environment variables', slug: 'reference/environment-variables' },
						{ label: 'Limits and constants', slug: 'reference/limits-and-constants' },
						{ label: 'Glossary', slug: 'reference/glossary' },
					],
				},
				{
					label: 'Compatibility',
					items: [
						{ label: 'CPUI version matrix', slug: 'compatibility/version-matrix' },
						{ label: 'How compatibility is maintained', slug: 'compatibility/how-maintained' },
						{ label: 'Capability fallbacks', slug: 'compatibility/capability-fallbacks' },
					],
				},
				{
					label: 'Project',
					items: [
						{ label: 'Design notes', slug: 'project/design-notes' },
						{ label: 'Changelog', slug: 'project/changelog' },
						{ label: 'FAQ / Troubleshooting', slug: 'project/faq' },
						{ label: 'Contributing', slug: 'project/contributing' },
						{ label: 'Unofficial-project notice', slug: 'project/unofficial-notice' },
						{ label: 'License', slug: 'project/license' },
					],
				},
			],
			// NOTE: Starlight has no `footer` config key (verified: build rejects it).
			// The unofficial notice lives on the home page and project/unofficial-notice.
			customCss: ['./src/styles.css'],
		}),
	],
});
