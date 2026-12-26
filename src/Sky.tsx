/** What the statues stand in front of: day in the light theme, night in the dark one. Its colours are in
 *  styles.css; what belongs to the other time of day has no colour. */
const STARS = [[90, 40, 1.6], [210, 96, 1.2], [330, 34, 1.4], [470, 78, 1.1], [590, 28, 1.7], [700, 104, 1.2], [800, 48, 1.3], [1010, 120, 1.2], [1080, 30, 1.6], [1060, 86, 1.1]] as const;

export function Sky() {
  return (
    <svg className="sky" viewBox="0 0 1200 240" preserveAspectRatio="xMaxYMin slice" aria-hidden="true">
      <g className="stars">{STARS.map(([x, y, r]) => <circle key={x} cx={x} cy={y} r={r} />)}</g>
      <circle className="light" cx="1146" cy="42" r="24" />
      {/* Takes a piece out of the moon. */}
      <circle className="shade" cx="1135" cy="36" r="21" />
      <g className="clouds">
        <path d="M430 74a16 16 0 0 1 16-16 24 24 0 0 1 45-6 18 18 0 0 1 27 22z" />
        <path d="M820 112a13 13 0 0 1 13-13 20 20 0 0 1 37-5 15 15 0 0 1 23 18z" />
      </g>
    </svg>
  );
}

/** The top edge of a hill, over whatever is behind it. */
export function Hill({ d }: { d: string }) {
  return <svg className="hill" viewBox="0 0 1200 60" preserveAspectRatio="none" aria-hidden="true"><path d={d} /></svg>;
}
