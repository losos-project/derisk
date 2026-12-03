import { ICONS, type IconName } from "./icons/icons.ts";

/** A symbolic icon, drawn in the current text colour. */
export function Icon({ name, size = 16 }: { name: IconName; size?: number }) {
  const icon = ICONS[name];
  return (
    <svg
      className="dt-icon"
      width={size}
      height={size}
      viewBox={icon.viewBox}
      aria-hidden="true"
      focusable="false"
    >
      {icon.paths.map((d, i) => (
        <path key={i} d={d} fill="currentColor" />
      ))}
    </svg>
  );
}
