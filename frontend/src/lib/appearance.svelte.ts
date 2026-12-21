// The theme preference, shared by the layout (applies it) and Settings (changes it).

import { applyTheme, loadThemePreference, type ThemePreference } from '#lib/theme.ts';

const darkQuery = () => window.matchMedia('(prefers-color-scheme: dark)');

class Appearance {
	theme = $state<ThemePreference>('system');

	/** Applies the saved preference and follows OS changes while it is `system`. */
	init() {
		this.set(loadThemePreference(localStorage));
		darkQuery().addEventListener('change', () => {
			if (this.theme === 'system') this.set('system');
		});
	}

	set(preference: ThemePreference) {
		this.theme = preference;
		applyTheme(preference, darkQuery().matches, document.documentElement.classList, localStorage);
	}
}

export const appearance = new Appearance();
