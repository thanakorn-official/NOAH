/** The other PCs whose files the AIs here can use, and the other way round. */
import { Actions, Badge, Box, Button, CopyButton, Dialog, Field, Form, Hint, Item, Problem as Wrong, Section, Tile, type Toast } from "@noah/ui";
import { Check, Copy, KeyRound, Link2, Monitor, MonitorSmartphone, Unplug } from "@noah/ui/signs";
import { useId, useState } from "react";
import { api, type Hands, type Pair, type PairProblem } from "../api";
import { pairText, type Language, type T } from "../i18n";

/** A PC that was invited: what to enter over there. */
function Invitation({ pair, addresses, t, onDrop }: { pair: Pair; addresses: string[]; t: T; onDrop: () => void }) {
  const copy = (text: string) => <CopyButton small kind="quiet" icon={Copy} doneIcon={Check} text={text} name={t("copy")} done={t("copied")} />;
  return (
    <Item picture={<Tile icon={MonitorSmartphone} />} title={t("pair.waiting")} text={t("pair.how")} end={<Button small onClick={onDrop}>{t("pair.drop")}</Button>}>
      <dl className="invitation">
        <dt>{t("pair.address")}</dt>
        {addresses.length > 0 ? addresses.map((address) => <dd key={address}><code>{address}</code>{copy(address)}</dd>) : <dd>{t("pair.noNetwork")}</dd>}
        <dt>{t("pair.key")}</dt><dd><code>{pair.key}</code>{copy(pair.key ?? "")}</dd>
      </dl>
    </Item>
  );
}

function Join({ language, t, onJoined, onClose }: { language: Language; t: T; onJoined: () => void; onClose: () => void }) {
  const [working, setWorking] = useState(false);
  const [problem, setProblem] = useState<PairProblem | null>(null);
  const form = useId();
  const join = (data: FormData) => {
    setProblem(null);
    setWorking(true);
    api.pairJoin(String(data.get("address") ?? ""), String(data.get("key") ?? "")).then(onJoined, (why: PairProblem) => { setProblem(why); setWorking(false); });
  };
  return (
    <Dialog title={t("pair.enter")} text={t("pair.enterHint")} close={{ name: t("close"), run: onClose }}
      actions={<Button type="submit" form={form} kind="primary" icon={Link2} disabled={working}>{t(working ? "pair.joining" : "pair.join")}</Button>}>
      <Form id={form} onSend={join}>
        <Field label={t("pair.address")} name="address" needed={t("pair.addressNeeded")} placeholder="192.168.1.20" hint={t("pair.addressHint")} />
        <Field label={t("pair.key")} name="key" needed={t("pair.keyNeeded")} placeholder="XXXXX-XXXXX-XXXXX-XXXXX" />
        {problem && <Wrong>{pairText(language, problem)}</Wrong>}
      </Form>
    </Dialog>
  );
}

export function Pairs({ hands, language, say, t, onChanged }: { hands: Hands; language: Language; say: (toast: Omit<Toast, "id">) => void; t: T; onChanged: () => void }) {
  const [joining, setJoining] = useState(false);
  const [removing, setRemoving] = useState<Pair | null>(null);
  const [working, setWorking] = useState(false);
  const [problem, setProblem] = useState<PairProblem | null>(null);
  const run = (work: Promise<unknown>) => {
    setProblem(null);
    setWorking(true);
    void work.then(undefined, setProblem).finally(() => { setWorking(false); onChanged(); });
  };
  const { pairs, addresses, port, pc } = hands;
  return (
    <Section title={t("pair.title")} hint={t("pair.hint", { name: pc })}>
      {pairs.length > 0 && (
        <Box label={t("pair.title")}>
          {pairs.map((pair) => (pair.waiting ? <Invitation key={pair.id} pair={pair} addresses={addresses} t={t} onDrop={() => run(api.pairRemove(pair.id))} /> : (
            <Item key={pair.id} picture={<Tile icon={Monitor} off={!pair.online} />} title={pair.name ?? pair.address} text={pair.online ? pair.address : t("pair.offlineHint")}
              end={<><Badge dot tone={pair.online ? "good" : "plain"}>{t(pair.online ? "pair.online" : "pair.offline")}</Badge><Button small kind="quiet" icon={Unplug} aria-label={`${t("pair.remove")} ${pair.name ?? ""}`} onClick={() => setRemoving(pair)}>{t("pair.remove")}</Button></>} />
          )))}
        </Box>
      )}
      {pairs.length > 0 && port === null && <Wrong>{pairText(language, "port")}</Wrong>}
      {problem && <Wrong close={{ name: t("close"), run: () => setProblem(null) }}>{pairText(language, problem)}</Wrong>}
      <Actions>
        {!pairs.some((pair) => pair.waiting) && <Button icon={KeyRound} disabled={working} onClick={() => run(api.pairInvite())}>{t("pair.invite")}</Button>}
        <Button icon={Link2} disabled={working} onClick={() => setJoining(true)}>{t("pair.enter")}</Button>
      </Actions>
      <Hint>{t("pair.network")}</Hint>
      {joining && <Join language={language} t={t} onClose={() => setJoining(false)} onJoined={() => { setJoining(false); say({ text: t("pair.done") }); onChanged(); }} />}
      {removing && (
        <Dialog danger title={t("pair.removeAsk", { name: removing.name ?? "" })} text={t("pair.removeHint")} close={{ name: t("cancel"), run: () => setRemoving(null) }}
          actions={<Button kind="danger" onClick={() => { run(api.pairRemove(removing.id)); setRemoving(null); }}>{t("pair.remove")}</Button>} />
      )}
    </Section>
  );
}
