/** Splits search output marked with \u0002 … \u0003 into plain and matched parts. */
export function splitHighlights(text: string): { text: string; match: boolean }[] {
	const parts: { text: string; match: boolean }[] = [];
	const chunks = text.replaceAll('\u0003', '\u0002').split('\u0002');
	for (const [i, chunk] of chunks.entries()) {
		// Odd chunks sit between a start and an end marker.
		if (chunk) parts.push({ text: chunk, match: i % 2 === 1 });
	}
	return parts;
}
