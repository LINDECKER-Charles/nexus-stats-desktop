function svgDataUri(width: number, height: number, hue: number, label: string): string {
  const svg =
    `<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}">` +
    `<defs><linearGradient id="g" x1="0" y1="0" x2="1" y2="1">` +
    `<stop offset="0" stop-color="hsl(${hue},55%,42%)"/>` +
    `<stop offset="1" stop-color="hsl(${(hue + 50) % 360},60%,16%)"/>` +
    `</linearGradient></defs><rect width="100%" height="100%" fill="url(#g)"/>` +
    `<text x="50%" y="50%" fill="#fff" font-family="sans-serif" font-size="${height / 3}" ` +
    `text-anchor="middle" dominant-baseline="central">${label}</text></svg>`;
  return `data:image/svg+xml;charset=utf-8,${encodeURIComponent(svg)}`;
}

function initials(name: string): string {
  return name
    .split(/\s+/)
    .slice(0, 2)
    .map((word) => word.charAt(0).toUpperCase())
    .join('');
}

export function thumbnail(name: string, hue: number): string {
  return svgDataUri(320, 180, hue, initials(name));
}

export function avatar(name: string, hue: number): string {
  return svgDataUri(96, 96, hue, initials(name));
}

export function profileUrl(name: string): string {
  return `https://www.nexusmods.com/profile/${name}`;
}
