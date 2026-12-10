import { describe, expect, it } from 'vitest';
import { renderMarkdown } from './markdown';

describe('renderMarkdown', () => {
	it('renders common Markdown', () => {
		const html = renderMarkdown('# Title\n\n- **bold** item\n- `code`');
		expect(html).toContain('<h1>Title</h1>');
		expect(html).toContain('<strong>bold</strong>');
		expect(html).toContain('<code>code</code>');
	});

	it('strips scripts, handlers and javascript: links', () => {
		const html = renderMarkdown(
			'<script>alert(1)</script><img src=x onerror="alert(1)">\n\n[x](javascript:alert(1))\n\n<a href="javascript:alert(1)">y</a>'
		);
		expect(html).not.toContain('<script');
		expect(html).not.toContain('onerror');
		expect(html).not.toMatch(/href="javascript:/i);
	});
});
