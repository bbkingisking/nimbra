# Writing help: the user's own model (on this computer, their API key, or their installed
# Claude Code or Codex) summarizing, translating and editing mail. Settings › AI, the
# reader's card, and what went wrong.

## Where requests go

ai-provider-local = På denne { -device }
ai-provider-anthropic = Anthropic API
ai-provider-openai = OpenAI API
ai-provider-custom = Anden tjeneste
ai-provider-claude-code = Claude Code
ai-provider-codex = Codex
# The card's line naming where it ran, before the model: "On this Mac · qwen3.5:9b".
ai-source-local = På denne { -device }

## Settings › AI

settings-tab-ai = AI
settings-ai-on = Skrivehjælp
settings-ai-on-detail = Resuméer, oversættelser og redigeringer fra en model, du selv vælger. Nimbra har ingen server selv: forespørgsler går kun derhen, hvor du vælger nedenfor.
settings-ai-missing-model = Vælg en model herunder. Indtil da er Skrivehjælp skjult i din mail.
settings-ai-missing-key = Tilføj din API-nøgle herunder. Indtil da er Skrivehjælp skjult i din mail.
settings-ai-missing-program = Programmet er ikke installeret, hvor Nimbra leder. Installer det og log ind, eller vælg en anden udbyder. Indtil da er Skrivehjælp skjult i din mail.
settings-ai-missing-address = Denne adresse kan ikke bruges: den skal bruge https eller almindelig http til localhost. Indtil det er rettet, er Skrivehjælp skjult i din mail.
settings-ai-provider = Hvor forespørgsler går hen
settings-ai-provider-label = Udbyder
settings-ai-stays-local = Bliver på denne { -device }: din mail sendes ingen steder hen.
# { $provider }: a company ("Anthropic") or a service's address.
settings-ai-sends-to = Sender den mail, du spørger om, til { $provider } på deres vilkår.
settings-ai-address = Adresse
settings-ai-address-local-detail = Hvor Ollama, LM Studio, llama.cpp eller Jan lytter på denne { -device }.
settings-ai-address-detail = Tjenestens OpenAI-kompatible adresse, der starter med https://.
settings-ai-address-invalid = Brug en https://-adresse eller en http://-adresse på denne { -device }.
settings-ai-detecting = Leder efter Ollama og LM Studio…
# { $runtimes }: the names of what answered, "Ollama, LM Studio".
settings-ai-detected = Kører nu: { $runtimes }
settings-ai-detected-none = Intet kører på de sædvanlige adresser.
settings-ai-install-hint = Installér Ollama eller LM Studio, og hent derefter en model som qwen3.5:9b eller gemma4:12b.
settings-ai-key = API-nøgle
settings-ai-key-placeholder = Indsæt din API-nøgle
settings-ai-key-detail = Gemmes i { -secrets } og vises aldrig igen.
settings-ai-key-optional = Kun hvis tjenesten beder om en. Gemmes i { -secrets }.
settings-ai-key-saved = Gemt i { -secrets }.
settings-ai-key-save = Gem
settings-ai-key-forget = Glem
settings-ai-model = Model
settings-ai-model-default = Standard
settings-ai-model-detail = De modeller, denne udbyder tilbyder dig.
settings-ai-models-loading = Indlæser modeller…
settings-ai-models-unavailable = Ingen modeller
settings-ai-models-none = Udbyderen tilbyder ingen modeller.
settings-ai-models-none-local = Ingen modeller endnu. Hent en, og klik så på Opdater.
settings-ai-models-no-runtime = Intet kører. Start Ollama eller LM Studio, og klik så på Opdater.
settings-ai-models-no-key = Gem din API-nøgle først.
settings-ai-models-refused = Nøglen blev afvist.
settings-ai-refresh = Opdater
settings-ai-cli-program = Program
settings-ai-cli-missing = Ikke fundet. Installér det, log ind, og åbn så dette igen.
settings-ai-cli-flatpak = Ikke tilgængelig i Flatpak. Brug en model på denne { -device } eller en API-nøgle.
settings-ai-cli-model-detail = Standard er den model, Claude Code vælger. De andre er altid den nyeste af deres slags.
settings-ai-codex-model-detail = Den model, Codex vælger for dig.
settings-ai-claude-code-note = Kører gennem din egen Claude Code, på dit Claude-abonnement og på Anthropics vilkår. Nimbra læser aldrig dit login og giver det ingen værktøjer.
settings-ai-codex-note = Kører gennem din egen Codex, på dit ChatGPT-abonnement eller din nøgle og på OpenAIs vilkår. Nimbra læser aldrig dit login og stopper det, hvis det prøver at bruge et værktøj.
settings-ai-try = Prøv det
settings-ai-try-detail = Retter en kort sætning for at se, om den svarer.
settings-ai-try-button = Prøv
settings-ai-try-running = Spørger…
# { $answer }: the model's answer.
settings-ai-try-worked = Det virker: “{ $answer }”
settings-ai-facts = Sådan virker det
settings-ai-fact-server = Nimbra har ingen AI-tjeneste og ingen server imellem: den taler direkte med den udbyder, du vælger, med din egen nøgle eller dit eget login.
settings-ai-fact-review = En model sender, flytter eller ændrer intet. Du ser hvert svar først og vælger, hvad du vil beholde.
settings-ai-fact-tools = Modeller får den tekst, du spørger om, og intet andet: ingen værktøjer, ingen filer, ingen anden mail.

## The reader's card

ai-card-summary = Resumé
# { $language }: the language's own name, "Deutsch".
ai-card-translation = Oversættelse · { $language }
ai-card-thinking = Tænker…
ai-card-copy = Kopiér
ai-card-again = Prøv igen
ai-card-close = Luk
ai-card-open-settings = Åbn Indstillinger
# { $provider }: a company ("Anthropic") or a service's address.
ai-card-notice = Dette sender samtalen til { $provider } på deres vilkår. Du bliver kun spurgt én gang.
ai-card-continue = Fortsæt
ai-card-cancel = Annuller
ai-menu-summarize = Opsummer
ai-menu-translate = Oversæt besked
ai-menu-translate-to = Oversæt til…
ai-language-search = Søg efter sprog
# The last row of the list of languages while the search names none of them:
# { $language } is what was typed, used as the language.
ai-menu-translate-typed = Oversæt til “{ $language }”
ai-review-go = Start

## The composer's writing help: ⌘J's menu and the card above the message

ai-compose-tip = Skrivehjælp
ai-menu-write = Skriv…
ai-menu-reply = Svar…
ai-menu-tone = Skift tone…
ai-menu-ask = Spørg…
ai-menu-back = Tilbage
ai-action-write = Skriv
ai-action-reply = Svar
ai-action-improve = Forbedr
ai-action-fix-grammar = Ret grammatik
ai-action-shorten = Forkort
ai-action-expand = Uddyb
ai-action-ask = Spørg
ai-tone-friendlier = Venligere
ai-tone-more-formal = Mere formel
ai-tone-more-direct = Mere direkte
ai-tone-more-confident = Mere selvsikker
ai-card-title = Skrivehjælp
ai-ask-write = Hvad skal der stå?
ai-ask-reply = Hvad skal svaret sige? (valgfrit)
ai-ask-ask = Hvad skal ændres?
# Quick answers for a reply: each is also what the model is told the reply should say.
ai-chip-accept = Accepter
ai-chip-decline = Afslå høfligt
ai-chip-more-time = Bed om mere tid
# { $provider }: a company ("Anthropic") or a service's address.
ai-review-notice = Dette sender det, du har skrevet, og samtalen, du svarer på, til { $provider } på deres vilkår. Du bliver kun spurgt én gang.
ai-review-nothing = Skriv noget først, eller markér den tekst, der skal ændres.
ai-review-replace = Erstat
ai-review-insert = Indsæt
ai-review-apply-tip = Sæt det ind i beskeden
ai-review-stop = Stop
ai-review-discard = Kassér

## What went wrong (`AiError`)

ai-error-not-set-up = Skrivehjælp er ikke sat op endnu: vælg en udbyder og en model i Indstillinger › AI.
ai-error-bad-endpoint = Den adresse kan ikke bruges. Brug https://, eller kun http:// på denne { -device }.
ai-error-unreachable = Intet svarede. Kører modellen, og er du online?
ai-error-unauthorized = Nøglen eller login blev afvist.
ai-error-rate-limited = Udbyderen har travlt, eller dit abonnements grænse er nået. Prøv igen senere.
ai-error-no-such-model = Den model er ikke tilgængelig. Vælg en anden i Indstillinger › AI.
ai-error-too-long = Det er for langt til denne model.
ai-error-provider = Udbyderen kunne ikke svare denne gang.
ai-error-bad-answer = Svaret kunne ikke læses.
ai-error-cli-missing = Programmet er ikke installeret der, hvor Nimbra leder.
ai-error-cli-signed-out = Det er ikke logget ind. Åbn det i en terminal, og log ind først.
ai-error-tool-refused = Det prøvede at bruge et værktøj, så Nimbra stoppede det.
ai-error-timed-out = Intet svar i tide.
ai-error-cancelled = Stoppet.
