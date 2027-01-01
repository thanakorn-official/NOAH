/** What can be done with a command line program that is on this PC: its accounts, signing out, and removing it. */
import { Actions, Button, Dialog, Hint, IconButton, Logo, Meters, Problem, Progress, Radio, Section, Side, Tile } from "@noah/ui";
import { LogIn, LogOut, Trash2, UserPlus, X } from "@noah/ui/signs";
import { useId, useState } from "react";
import { api, type Cli } from "../api";
import type { Language, T } from "../i18n";
import { limits, StateBadge } from "./CliCard";
import { accountName, cliState, planName, signOutAsk } from "./model";

const MOST_ACCOUNTS = 8;
type Asking = { what: "signOut" | "uninstall" } | { what: "remove"; account: string; name: string };

export function CliSide({ cli, busy, problem, language, t, run, onClose }: {
  cli: Cli; busy: boolean; problem: string | null; language: Language; t: T; run: (work: Promise<void>) => Promise<void>; onClose: () => void;
}) {
  const [asking, setAsking] = useState<Asking | null>(null);
  const [working, setWorking] = useState(false);
  const group = useId();
  const { id, name, accounts } = cli;
  const off = busy || working;
  const state = cliState(cli, true);
  const meters = limits(cli, language, t);

  const act = (work: Promise<void>) => {
    setAsking(null);
    setWorking(true);
    void run(work).finally(() => setWorking(false));
  };

  let question: { title: string; text: string; button: string; yes: () => void } | null = null;
  if (asking?.what === "signOut") {
    question = { title: t("cli.signOutTitle", { name }), text: t(signOutAsk(cli), { name }), button: t(cli.signOut === "window" ? "cli.signOutOpen" : "cli.signOut"), yes: () => act(api.signOutCli(id)) };
  } else if (asking?.what === "uninstall") {
    question = { title: t("uninstallAsk", { name }), text: t("cli.uninstallHint", { name }), button: t("uninstall"), yes: () => { onClose(); act(api.uninstallCli(id)); } };
  } else if (asking?.what === "remove") {
    question = { title: t("cli.removeAccountAsk", { account: asking.name }), text: t("cli.removeAccountHint"), button: t("cli.removeAccount"), yes: () => act(api.removeCliAccount(id, asking.account)) };
  }

  return (
    <Side of={id} title={name} close={{ name: t("closeDetails"), run: onClose }}>
      <div className="ai-head">
        <Tile><Logo of={id} name={name} size={24} /></Tile>
        <p>{[cli.maker, planName(cli.usage?.plan ?? cli.plan)].filter(Boolean).join(", ")}</p>
        <StateBadge cli={cli} t={t} />
      </div>
      {(cli.work || cli.waiting) && <Progress text={t(cli.work ? `cli.${cli.work}` : "cli.waiting")} />}
      {problem && <Problem>{problem}</Problem>}
      {(state === "signedOut" || state === "present") && !cli.waiting && <Actions fill><Button kind="primary" icon={LogIn} disabled={off} onClick={() => act(api.signInCli(id))}>{t("cli.signIn")}</Button></Actions>}
      {meters.length > 0 && <Meters items={meters} />}
      {accounts.length > 0 && (
        <Section title={t("cli.accounts")}>
          <div className="ui-box" role="radiogroup" aria-label={t("cli.accounts")}>
            {accounts.map((account, at) => {
              const called = accountName(account, at, t);
              return (
                <div key={account.id ?? "own"} className="account">
                  <Radio name={group} checked={account.active} disabled={off} onChange={() => act(api.chooseCliAccount(id, account.id))}>
                    {called}{account.id === null && account.name && <small>{t("cli.ownAccount")}</small>}
                  </Radio>
                  {account.id !== null && <IconButton small kind="quiet" icon={X} disabled={off} name={`${t("cli.removeAccount")} ${called}`} onClick={() => account.id !== null && setAsking({ what: "remove", account: account.id, name: called })} />}
                </div>
              );
            })}
          </div>
          {accounts.length > 1 && <Hint>{t("cli.accountsHint", { name })}</Hint>}
          {accounts.length < MOST_ACCOUNTS && <Actions><Button icon={UserPlus} disabled={off} onClick={() => act(api.addCliAccount(id))}>{t("cli.addAccount")}</Button></Actions>}
        </Section>
      )}
      {cli.version && <dl className="facts"><dt>{t("version")}</dt><dd>{cli.version}</dd></dl>}
      <div className="stack">
        {cli.signOut && cli.signedIn && <Button kind="quiet" flush icon={LogOut} disabled={off} onClick={() => setAsking({ what: "signOut" })}>{t("cli.signOut")}</Button>}
        <Button kind="quiet" tone="danger" flush icon={Trash2} disabled={off} onClick={() => setAsking({ what: "uninstall" })}>{t("uninstall")}</Button>
      </div>
      {question && (
        <Dialog danger title={question.title} text={question.text} close={{ name: t("cancel"), run: () => setAsking(null) }}
          actions={<Button kind="danger" onClick={question.yes}>{question.button}</Button>} />
      )}
    </Side>
  );
}
