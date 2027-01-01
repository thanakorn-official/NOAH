import type { Icon, Statue } from "@noah/ui";
import { Download, ExternalLink, Play } from "@noah/ui/signs";
import * as statues from "@noah/ui/statues";
import type { Action } from "./model";

const BY_ID: Readonly<Record<string, Statue>> = statues;
/** A program the catalogue has and @noah/ui has no statue of yet is shown as NOAH's own. */
export const statueOf = (id: string): Statue => BY_ID[id] ?? statues.noah;

export const ICON: Record<Action, Icon> = { open: Play, install: Download, update: Download, link: ExternalLink };
