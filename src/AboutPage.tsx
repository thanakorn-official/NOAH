/** Who made NOAH and its programs, and under which licence. */
import { About, Mark } from "@noah/ui";
import licence from "../LICENSE?raw";
import type { Program } from "./api";
import type { Language, T } from "./i18n";
import { markOf } from "./ProgramPanel";

const notices = () => import("../THIRD_PARTY_NOTICES.txt?raw").then((file) => file.default);

export function AboutPage({ version, programs, language, t }: { version: string; programs: Program[]; language: Language; t: T }) {
  return (
    <div className="about">
      <About of="noah" name="NOAH" version={version} language={language} licence={licence} parts={notices} note={t("about.trademarks")} />
      <section>
        <h2>{t("about.programs")}</h2>
        <p className="lead">{t("about.programsHint")}</p>
        <ul>
          {programs.map((program) => (
            <li key={program.id}>
              <Mark of={markOf(program.id)} size={40} />
              <span>{program.name}<small>{program.short[language]}</small></span>
              <em>{program.installed ?? t("state.get")}</em>
            </li>
          ))}
        </ul>
      </section>
    </div>
  );
}
