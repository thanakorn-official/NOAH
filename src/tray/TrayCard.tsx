/** The card beside NOAH's icon: the open programs that left their own icon to NOAH, and what each says. */
import { Actions, Button, Card, IconButton, Moai } from "@noah/ui";
import { X } from "@noah/ui/signs";
import { useCallback, useEffect, useState } from "react";
import { api, type Guest, type Settings } from "../api";
import { translator } from "../i18n";
import { saying } from "../programs/model";
import { statueOf } from "../programs/pictures";

export function TrayCard() {
  const [settings, setSettings] = useState<Settings | null>(null);
  const [guests, setGuests] = useState<Guest[]>([]);
  const load = useCallback(() => {
    void Promise.all([api.overview(), api.trayPrograms()]).then(([overview, open]) => { setSettings(overview.settings); setGuests(open); }, () => undefined);
  }, []);
  useEffect(() => {
    load();
    window.addEventListener("focus", load);
    // What a program says changes while the card is open.
    const timer = window.setInterval(() => { if (document.hasFocus()) load(); }, 2_000);
    return () => { window.removeEventListener("focus", load); window.clearInterval(timer); };
  }, [load]);
  const { language, theme } = settings ?? { language: "th", theme: "auto" };
  useEffect(() => {
    document.documentElement.lang = language;
    document.documentElement.dataset.theme = theme;
  }, [language, theme]);
  if (!settings) return null;

  const t = translator(settings.language);
  const tell = (id: string, quit: boolean) => { void api.trayTell(id, quit).catch(() => undefined).finally(load); };
  return (
    <Card of={statueOf("noah")} title="NOAH" text={guests.length > 0 ? t("tray.count", { count: guests.length }) : t("tray.none")} onFit={api.fitCard} onClose={api.closeCard}>
      {guests.length > 0 && (
        <ul className="guests">
          {guests.map((guest) => {
            const said = saying(guest);
            return (
              <li key={guest.id}>
                <button type="button" onClick={() => tell(guest.id, false)}>
                  <Moai of={statueOf(guest.id)} size={40} />
                  <span>{guest.name}{said && <small title={guest.said ?? undefined}>{said}</small>}</span>
                </button>
                <IconButton small kind="quiet" icon={X} name={t("tray.quit", { name: guest.name })} onClick={() => tell(guest.id, true)} />
              </li>
            );
          })}
        </ul>
      )}
      <Actions fill><Button onClick={() => void api.trayWindow()}>{t("tray.window")}</Button></Actions>
    </Card>
  );
}
