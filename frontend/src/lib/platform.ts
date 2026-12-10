// Which kind of device Chitta runs on. Website blocking, the tray and keyboard
// shortcuts are desktop features; the phone app leaves them out.

export const isMobile =
	typeof navigator !== 'undefined' && /Android|iPhone|iPad/i.test(navigator.userAgent);
