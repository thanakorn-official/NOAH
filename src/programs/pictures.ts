import { MARK_NAMES, MOAIS, type Icon, type MarkName, type MoaiName } from "@noah/ui";
import { Download, ExternalLink, Play } from "lucide-react";
import type { Action } from "./model";

/** A program the catalogue has and @noah/ui has no picture of yet is shown as NOAH's own moai. */
export const moaiOf = (id: string): MoaiName => MOAIS.find((name) => name === id) ?? "noah";
export const markOf = (id: string): MarkName => MARK_NAMES.find((name) => name === id) ?? "noah";

export const ICON: Record<Action, Icon> = { open: Play, install: Download, update: Download, link: ExternalLink };
