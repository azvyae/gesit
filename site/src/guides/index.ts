import { type Locale, said } from "../site";
import { en } from "./en";
import { id } from "./id";
import type { Guide } from "./types";

export const guides: Record<Locale, readonly Guide[]> = {
    en: said("en", en),
    id: said("id", id),
};
