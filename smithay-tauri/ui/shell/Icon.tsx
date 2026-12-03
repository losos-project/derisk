import { ICONS, type IconName } from "./icons/icons.ts";

/** A symbolic icon, drawn in the current text colour. */
export function Icon({ name, size }: { name: IconName; size?: number }) {
  const icon = ICONS[name];
  const [, , vbW, vbH] = icon.viewBox.split(" ").map(Number);
  const side = size ?? vbW ?? 16;
  return (
    <svg
      className="dt-icon"
      width={side}
      height={size ?? vbH ?? side}
      viewBox={icon.viewBox}
      aria-hidden="true"
      focusable="false"
    >
      <g transform={icon.transform || undefined}>
        {icon.paths.map((d, i) => (
          <path key={i} d={d} fill="currentColor" />
        ))}
      </g>
    </svg>
  );
}
