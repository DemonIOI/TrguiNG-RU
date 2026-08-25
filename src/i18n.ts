/**
 * TrguiNG - next gen remote GUI for transmission torrent daemon
 * Copyright (C) 2023  qu1ck (mail at qu1ck.org)
 *
 * This program is free software: you can redistribute it and/or modify
 * it under the terms of the GNU Affero General Public License as published
 * by the Free Software Foundation, either version 3 of the License, or
 * (at your option) any later version.
 *
 * This program is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU Affero General Public License for more details.
 *
 * You should have received a copy of the GNU Affero General Public License
 * along with this program.  If not, see <https://www.gnu.org/licenses/>.
 */

import i18n from "i18next";
import { initReactI18next } from "react-i18next";
import ru from "locales/ru.json";

export const SupportedLanguages = [
    { value: "en", nativeLabel: "English" },
    { value: "ru", nativeLabel: "Русский" },
] as const;

export type SupportedLanguage = typeof SupportedLanguages[number]["value"];

// English strings are used as translation keys, so the "en" resource is
// intentionally empty: missing keys render as the key itself.
export function initI18n(language: string) {
    const lng = SupportedLanguages.some((l) => l.value === language) ? language : "en";
    void i18n
        .use(initReactI18next)
        .init({
            lng,
            fallbackLng: "en",
            resources: {
                en: { translation: {} },
                ru: { translation: ru },
            },
            keySeparator: false,
            nsSeparator: false,
            interpolation: { escapeValue: false },
            returnEmptyString: false,
        });
}

export function detectLanguage(): SupportedLanguage {
    const lang = navigator.language?.slice(0, 2);
    return SupportedLanguages.some((l) => l.value === lang) ? lang as SupportedLanguage : "en";
}

export default i18n;
