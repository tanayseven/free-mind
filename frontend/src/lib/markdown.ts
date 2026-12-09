import { marked } from 'marked';
import DOMPurify from 'dompurify';

/**
 * Renders a note's Markdown to HTML that is safe to insert: pasted text can
 * carry HTML, and the webview can call into the app, so scripts, event
 * handlers and unsafe URLs are stripped.
 */
export function renderMarkdown(source: string): string {
	const html = marked.parse(source, { async: false, gfm: true, breaks: true });
	return DOMPurify.sanitize(html, { USE_PROFILES: { html: true } });
}
