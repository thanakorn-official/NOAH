/** What can be done with the chosen programs at once, floating at the foot of the page. */
import { Box, Button, Dialog, Several, Switch } from "@noah/ui";
import { Download, Play, SlidersHorizontal, Trash2, X } from "@noah/ui/signs";
import { useState } from "react";
import { api, type Program } from "../api";
import type { T } from "../i18n";
import { alike, batch, ids, names } from "./model";
import type { Orders } from "./usePrograms";

export function SelectionBar({ programs, oneTray, busy, orders, t, onClose }: {
  programs: Program[]; oneTray: boolean; busy: boolean; orders: Orders; t: T; onClose: () => void;
}) {
  const [asking, setAsking] = useState<"update" | "uninstall" | "settings" | null>(null);
  const { install, update, open, installed, inTray, elsewhere } = batch(programs);
  const closing = update.filter(({ running }) => running);
  const close = { name: t("cancel"), run: () => setAsking(null) };
  const start = (work: Promise<string[] | void>) => { setAsking(null); onClose(); orders.runMany(work); };
  const set = (work: Promise<void>) => orders.runMany(work);

  return (
    <>
      <Several text={t("batch.title", { count: programs.length })} close={{ name: t("batch.drop"), run: onClose }} closeIcon={X} hint={elsewhere.length > 0 && t("batch.elsewhere", { names: names(elsewhere) })}>
        {install.length > 0 && <Button small kind="primary" icon={Download} disabled={busy} onClick={() => start(api.installMany(ids(install)))}>{t("batch.install", { count: install.length })}</Button>}
        {update.length > 0 && <Button small kind={install.length > 0 ? "plain" : "primary"} icon={Download} disabled={busy} onClick={() => (closing.length > 0 ? setAsking("update") : start(api.installMany(ids(update))))}>{t("batch.update", { count: update.length })}</Button>}
        {open.length > 0 && <Button small icon={Play} onClick={() => start(Promise.all(open.map(({ id }) => api.open(id))).then(() => undefined))}>{t("batch.open", { count: open.length })}</Button>}
        {installed.length > 0 && <Button small icon={SlidersHorizontal} onClick={() => setAsking("settings")}>{t("settings")}</Button>}
        {installed.length > 0 && <Button small kind="quiet" tone="danger" icon={Trash2} disabled={busy} onClick={() => setAsking("uninstall")}>{t("batch.uninstall", { count: installed.length })}</Button>}
      </Several>
      {asking === "update" && (
        <Dialog title={t("batch.updateAsk", { count: update.length })} text={t("updateAllAsk", { names: names(closing) })} close={close}
          actions={<Button kind="primary" onClick={() => start(api.installMany(ids(update)))}>{t("updateShort")}</Button>} />
      )}
      {asking === "uninstall" && (
        <Dialog danger title={t("batch.uninstallAsk", { count: installed.length })} text={<><strong>{names(installed)}</strong><br />{t("uninstallHint")} {installed.some(({ running }) => running) && t("uninstallRunning")}</>} close={close}
          actions={<Button kind="danger" onClick={() => start(api.uninstallMany(ids(installed)))}>{t("batch.uninstall", { count: installed.length })}</Button>} />
      )}
      {asking === "settings" && (
        <Dialog title={t("batch.settings", { count: installed.length })} text={names(installed)} close={{ name: t("close"), run: () => setAsking(null) }}>
          <Box plain>
            <Switch label={t("autoUpdate")} on={alike(installed.map(({ autoUpdate }) => autoUpdate))} onChange={(on) => set(api.setAutoUpdate(ids(installed), on))} />
            {oneTray && inTray.length > 0 && <Switch label={t("ownTray")} hint={inTray.length < installed.length ? t("batch.only", { names: names(inTray) }) : t("batch.ownTrayHint")} on={alike(inTray.map(({ ownTray }) => ownTray))} onChange={(on) => set(api.setOwnTray(ids(inTray), on))} />}
          </Box>
        </Dialog>
      )}
    </>
  );
}
