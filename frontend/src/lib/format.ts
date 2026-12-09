/** "just now", "for 12 min", "for 1 h 5 min". */
export function formatElapsed(ms: number): string {
	const minutes = Math.floor(ms / 60_000);
	if (minutes < 1) return 'just now';
	if (minutes < 60) return `for ${minutes} min`;
	return `for ${Math.floor(minutes / 60)} h ${minutes % 60} min`;
}
