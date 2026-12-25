/** What can be done with a command line program that is on this PC: its accounts, signing out, and removing it. */
import { Actions, Ask, Button, Hint, IconButton, Panel } from "@noah/ui";
import { LogOut, Trash2, UserPlus, X } from "lucide-react";
import { useId, useState } from "react";
import { api, type Cli } from "./api";
import type { T } from "./i18n";
import { accountName, signOutAsk } from "./model";

const MOST_ACCOUNTS = 8;
type Asking = { what: "signOut" | "uninstall" } | { what: "remove"; account: string; name: string };

export function CliManage({ cli, busy, t, run }: { cli: Cli; busy: boolean; t: T; run: (work: Promise<void>) => void }) {
  const [asking, setAsking] = useState<Asking | null>(null);
  const [working, setWorking] = useState(false);
  const group = useId();
  const name = cli.name;
  const off = busy || working;

  const act = (work: Promise<void>) => {
    setAsking(null);
    setWorking(true);
    run(work.finally(() => setWorking(false)));
  };

  let question: { text: string; button: string; yes: () => void } | null = null;
  if (asking?.what === "signOut") {
    question = { text: t(signOutAsk(cli), { name }), button: t(cli.signOut === "window" ? "cli.signOutOpen" : "cli.signOut"), yes: () => act(api.signOutCli(cli.id)) };
  } else if (asking?.what === "uninstall") {
    question = { text: t("cli.uninstallAsk", { name }), button: t("uninstall"), yes: () => act(api.uninstallCli(cli.id)) };
  } else if (asking?.what === "remove") {
    question = { text: t("cli.removeAccountAsk", { account: asking.name }), button: t("cli.removeAccount"), yes: () => act(api.removeCliAccount(cli.id, asking.account)) };
  }

  return (
    <div className="provider-manage">
      <Panel>
        {cli.accounts.length > 0 && (
          <fieldset className="accounts" disabled={off}>
            <legend>{t("cli.accounts")}</legend>
            {cli.accounts.map((account, at) => {
              const { id } = account;
              const called = accountName(account, at, t);
              return (
                <div key={id ?? "own"} className="account">
                  <label>
                    <input type="radio" name={group} checked={account.active} onChange={() => act(api.chooseCliAccount(cli.id, id))} />
                    <span>{called}{id === null && account.name && <span className="details">{t("cli.ownAccount")}</span>}</span>
                  </label>
                  {id !== null && <IconButton kind="quiet" icon={X} name={`${t("cli.removeAccount")} ${called}`} onClick={() => setAsking({ what: "remove", account: id, name: called })} />}
                </div>
              );
            })}
            {cli.accounts.length > 1 && <Hint>{t("cli.accountsHint", { name })}</Hint>}
          </fieldset>
        )}
        {question ? (
          <Ask danger text={question.text}>
            <Button kind="danger" onClick={question.yes}>{question.button}</Button>
            <Button autoFocus onClick={() => setAsking(null)}>{t("cancel")}</Button>
          </Ask>
        ) : (
          <Actions>
            {cli.accounts.length > 0 && cli.accounts.length < MOST_ACCOUNTS && (
              <Button icon={UserPlus} disabled={off} onClick={() => act(api.addCliAccount(cli.id))}>{t("cli.addAccount")}</Button>
            )}
            {cli.signOut && cli.signedIn && <Button icon={LogOut} disabled={off} onClick={() => setAsking({ what: "signOut" })}>{t("cli.signOut")}</Button>}
            <Button icon={Trash2} disabled={off} onClick={() => setAsking({ what: "uninstall" })}>{t("uninstall")}</Button>
          </Actions>
        )}
      </Panel>
    </div>
  );
}
