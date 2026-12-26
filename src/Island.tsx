/** The programs as moai on the island: what each is for, the one thing to do next with it, and several chosen at once. */
import { Button, Moai } from "@noah/ui";
import type { Program } from "./api";
import type { Key, Language, T } from "./i18n";
import { first, stance, status, type Action } from "./model";
import { ICON, moaiOf } from "./ProgramPanel";
import { Hill, Sky } from "./Sky";
import { useMarquee } from "./useMarquee";

/** The hills behind the first platform and in front of it. */
const PLATFORMS = [
  ["extensions", "M0 60V34C170 6 330 2 520 22S900 50 1200 14V60Z"],
  ["toolkits", "M0 60V18C220 46 420 40 640 22S1040 6 1200 30V60Z"],
] as const;

export function statusText(program: Program, t: T): string {
  const { key, percent } = status(program);
  return t(key, percent === undefined ? {} : { percent });
}

const LABEL: Record<Action, Key> = { open: "open", install: "install", update: "updateShort", link: "toGet" };

function Stone({ program, chosen, language, t, onClick, onToggle, onDo }: {
  program: Program; chosen: boolean; language: Language; t: T;
  onClick: (event: React.MouseEvent) => void; onToggle: () => void; onDo: (action: Action) => void;
}) {
  const { id, name, work } = program;
  const { percent } = status(program);
  const next = first(program);
  const newer = program.update && program.installed && !work;
  return (
    <li className="stone" data-id={id} data-chosen={chosen ? "" : undefined}>
      <button type="button" className="stone-pick" aria-pressed={chosen} onClick={onClick}>
        <span className="ground"><Moai of={moaiOf(id)} size={118} state={stance(program)} filled={percent} /></span>
        <span className="plinth">
          <span className="stone-name">{name}{program.running && <i className="live" role="img" aria-label={t("state.running")} title={t("state.running")} />}</span>
          <span className={newer ? "stone-newer stone-short" : "stone-short"}>{newer ? t("state.update") : program.short[language]}</span>
        </span>
      </button>
      <label className="stone-tick" data-own-click="" title={t("choose", { name })}>
        <input type="checkbox" checked={chosen} aria-label={t("choose", { name })} onChange={onToggle} />
      </label>
      <div className="stone-do" data-own-click="">
        {work || !next ? <span className="stone-state" role={work ? "status" : undefined}>{statusText(program, t)}{percent !== undefined && <i style={{ width: `${percent}%` }} />}</span>
          : <Button icon={ICON[next]} data-next={next} aria-label={`${t(LABEL[next])} ${name}`} onClick={() => onDo(next)}>{t(LABEL[next])}</Button>}
      </div>
    </li>
  );
}

export function Island({ programs, chosen, choose, onDo, language, t }: {
  programs: Program[]; chosen: ReadonlySet<string>; choose: (ids: Set<string>) => void;
  onDo: (program: Program, action: Action) => void; language: Language; t: T;
}) {
  const { zone, box, shown, start, click, toggle } = useMarquee(programs.map(({ id }) => id), chosen, choose);
  return (
    <main className="scene" ref={zone} onPointerDown={start} data-drawing={box ? "" : undefined}>
      <Sky />
      {PLATFORMS.map(([section, hill]) => (
        <section key={section} className="platform" aria-label={t(section)}>
          <Hill d={hill} />
          <h2>{t(section)}<small>{t(`${section}.hint`)}</small></h2>
          <ul>
            {programs.filter((program) => program.section === section).map((program) => (
              <Stone key={program.id} program={program} chosen={shown.has(program.id)} language={language} t={t}
                onClick={(event) => click(program.id, event)} onToggle={() => toggle(program.id)} onDo={(action) => onDo(program, action)} />
            ))}
          </ul>
        </section>
      ))}
      {box && <div className="marquee" style={box} aria-hidden="true" />}
    </main>
  );
}
