// A counter bumped after any write, so lists and badges anywhere in the app
// reload when something changes elsewhere (e.g. a quick capture).

class Changes {
	version = $state(0);

	bump() {
		this.version++;
	}
}

export const changes = new Changes();
