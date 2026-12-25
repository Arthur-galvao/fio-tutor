# D — Rotas de entrega do tutor (Google AI) para brasileiro leigo

> **Adendo (24/12/2026):** esta pesquisa começou olhando para adultos com TDAH e altas habilidades, e por isso o texto fala tanto desse público. O Fio é para qualquer pessoa adulta e qualquer assunto. Os resultados citados valem para quem participou de cada estudo; usar as mesmas ideias com todo mundo é uma aposta nossa, ainda não medida.

**Data-âncora:** 2026-12-23 (America/Sao_Paulo). **Profundidade:** Fathom Full.
**Escopo:** decidir quais rotas de entrega são tecnicamente possíveis E permitidas pelos termos do Google hoje, para um brasileiro sem conhecimento de IA usar um tutor de aprendizagem com a própria conta Google (gratuita, AI Plus, AI Pro ou AI Ultra).
**Regra de evidência:** `[V]` = verificado no artefato primário oficial (com URL e data); `[E]` = estimativa, resumo secundário ou autorrelato; `[U]` = não verificado. Fontes oficiais do Google decidem; fóruns apenas nominam.

> **Aviso de escopo:** este documento é pesquisa técnica/termos, não parecer jurídico. A seção LGPD é triagem de risco, não aconselhamento legal.

---

## Decisão antecipada (detalhada e justificada nas seções seguintes)

**Pick verificado `[V]`: Gemini Skills (sucessor dos Gems) + Gemini Notebook compartilhado, nessa ordem.** O Skills é a única rota que entrega um tutor com persona/instruções persistentes usando a cota do próprio aluno (free, AI Plus, Pro ou Ultra), com arquivos de até 100 MB e uso no app mobile; o Gemini Notebook compartilhado é o melhor "tutor grounded em conteúdo" sem construção, com limites próprios por colaborador e dados não usados para treinar salvo feedback. **Gems compartilhados não existem mais para contas pessoais 18+ desde 17/12/2026** — não construir sobre eles. A rota (e) Antigravity CLI + casca local é **permitida** se rodar o harness não modificado via ACP/headless, mas não é entregável a um leigo e tem risco de privacidade alto no consumidor. `[V]` para os fatos; contagem de cliques `[E]`.

---

## 0. Cartão de restrição / aceitação (Step 0, revisado após primer)

- **Decisão:** escolher a rota de entrega (como o tutor chega ao aluno) que um brasileiro leigo consegue abrir, entrar e usar com a conta Google que já tem — gratuita ou Plus/Pro/Ultra — sem instalar infraestrutura, sem violar termos e com risco de privacidade aceitável para dados de saúde (TDAH).
- **Limites duros:**
  - Público: pessoa no Brasil, zero conhecimento de IA, provavelmente celular primeiro (Android/iOS) e talvez PC Windows.
  - Orçamento: o que a conta Google dela já dá; sem pagar API por token nem hospedar servidor.
  - Dados: diagnóstico de TDAH e conteúdo de aprendizagem = dado pessoal sensível no Brasil (LGPD art. 5º, II); a solução não pode exigir que o aluno entregue dados sensíveis a terceiros sem base legal.
  - Termos: rota precisa ser permitida pelos termos vigentes do Google; uso de credenciais/entitlements fora do runtime oficial é kill criterion.
  - Nenhum login, instalação ou conta alterada nesta pesquisa.
- **Critérios de aceitação (atributos):**
  1. **Atrito de entrada** (cliques do leigo: abrir link → entrar → conversar → saber onde continuar).
  2. **Permissão** (termos oficiais permitem compartilhar/entregar assim?).
  3. **Quota** (de quem é o compute: do aluno free/Plus/Pro/Ultra, do criador, ou paga?).
  4. **Persistência** (instruções, arquivos de conhecimento, memória entre chats, progresso).
  5. **Canal** (web, celular, offline/arquivos locais).
  6. **Privacidade e risco** (treinamento com dados, revisão humana, exposição de arquivos/instruções, dados de menores/ saúde).
- **Kill criteria:** exige credencial fora do runtime oficial; exige API paga; só funciona em desktop para o aluno; não persiste instruções; proíbe compartilhamento; expõe dados sensíveis por design; não disponível no Brasil.
- **Perguntas ao usuário:** nenhuma nesta rodada (o brief já fixou o público, o orçamento e a saída; o que falta é fato verificável, não preferência).

---

## 1. Primer (Step 0.5) — vocabulário e critérios do domínio

**Por que primer completo:** ignorância objetiva sobre o estado 2026-12 dos produtos Google (Gemini 4, Antigravity 2, planos AI Plus/Pro/Ultra, ACP/SDK, AI Studio apps). O domínio tem taxonomia própria que não mapeia 1:1 nas palavras do brief.

**Famílias de entrega (vocabulário):**
- **Artefato compartilhado dentro do app Gemini:** Gem compartilhado (link), Canvas compartilhado, notebook do NotebookLM compartilhado.
- **App hospedado pelo Google:** app do Google AI Studio (Build) publicado por link; app do Gemini Canvas.
- **Harness de agente:** Antigravity App (desktop), Antigravity CLI (`agy`), Antigravity SDK, ACP (Agent Client Protocol), headless (`agy -p`).
- **Engine/CLI de terceiro:** Gemini CLI (legado/migração para Antigravity CLI), Gemini API (key), Vertex AI.
- **Casca local:** app desktop próprio (Electron/Tauri/Python) que chama um engine permitido por interface suportada.

**Atributos que decidem (unidades/faixas):**
- cliques até a primeira resposta (contagem; alvo: ≤5);
- quota: free/Plus/Pro/Ultra do aluno vs. do autor vs. paga por token (R$);
- persistência: instruções (limite de caracteres), arquivos (tipos/quantidade/tamanho), memória entre chats (sim/não/escopo);
- disponibilidade: Brasil, Android/iOS, idade mínima (anos);
- termos: uso permitido de credenciais, compartilhamento, dados;
- privacidade: treinamento, revisão humana, retenção.

**Armadilhas/falhas comuns:** confundir "compartilhar Gem" com "abrir sem login"; achar que o Gem usa a quota do criador (em geral usa a de quem conversa); achar que Canvas compartilhado é app autônomo; achar que app do AI Studio tem quota grátis garantida; achar que Gemini CLI ainda aceita login de assinatura; achar que OAuth do Antigravity pode ser usado por script próprio; achar que "grátis" no AI Studio = sem coleta de dados.

**Nomes latentes (só vocabulário de busca, não candidatos):** Gems, Canvas, AI Studio Build, Antigravity App/CLI/SDK/ACP, Gemini CLI, Code Assist, Gemini API, NotebookLM, Google One AI, Gemini Enterprise, Workspace, AI Studio "Google AI plan in other apps", Gemini Live, Learning Coach/Guided Learning.

**Não resolvido no primer:** quais desses existem/estão disponíveis no Brasil em 2026-12-23 e com quais termos; ver seções abaixo.

---

## 2. Fotografia em 2026-12-23 (o que mudou e invalida rotas)

1. **Gems foram removidos para contas pessoais 18+ em 17/12/2026** e substituídos por **Skills**. Fonte oficial: [About the transition from Gems to skills](https://support.google.com/gemini/answer/18560919?hl=en) (sem data visível; acesso 2026-12-23) `[V]`:
   > “**November 17, 2026:** Gems transition to skills and become read only. You can still access your Gems, but can’t use or edit them, or create new ones.”
   > “**December 17, 2026:** Gems are removed from Gemini Apps. You’ll no longer be able to access your Gems.”
   > “If you’re under 18 and signed in to a personal Google account, your Gems will transition to skills at a later date.”
   > “**March 2027:** Workspace business, enterprise, and non-profit accounts.” / “**June 2027:** Workspace education accounts.”
   - Para o público-alvo (brasileiro 18+, conta pessoal), **a rota “Gem compartilhado” está morta hoje**. O que sobrou foram os **Skills**, com compartilhamento apenas por e-mail (não por link público) e várias limitações (ver §3a).
2. **Gemini CLI deixou de atender contas individuais em 18/06/2026**; virou produto enterprise e o caminho para free/AI Pro/Ultra é o Antigravity CLI. Fonte: [README oficial google-gemini/gemini-cli](https://github.com/google-gemini/gemini-cli) e [anúncio de transição, 19/05/2026](https://github.com/google-gemini/gemini-cli/discussions/27274) `[V]`.
3. **NotebookLM virou “Gemini Notebook” em 16/07/2026** (mesmo produto standalone). Fonte: [Google Blog, 16/07/2026](https://blog.google/innovation-and-ai/products/gemini-notebook/notebooklm-gemini-notebook) `[V]`.
4. **Antigravity 2.x ganhou app desktop, CLI (`agy`), Web, Mobile (Android 14+/iOS 26+), SDK Python e ACP**; o FAQ passou a permitir explicitamente “wrapping it with a third-party UI (for example, via Agent Client Protocol)” e `agy -p` headless. Fonte: [Antigravity FAQ](https://antigravity.google/docs/faq), [Termos Adicionais](https://antigravity.google/terms), [Get started](https://antigravity.google/docs/getting-started) (acesso 2026-12-23) `[V]`.
5. **Planos Google AI no Brasil (página oficial, acessada 2026-12-23)** `[V]` — [gemini.google/br/subscriptions](https://gemini.google/br/subscriptions/?hl=pt-BR):
   | Plano | Preço BRL/mês | Limite anunciado | Observações |
   |---|---|---:|---|
   | Sem custo financeiro (Free) | R$ 0 | padrão | App Gemini, Deep Research, Gemini Live, Canvas, Skills; 15 GB |
   | Google AI Plus | R$ 24,99 | 2× o padrão | Gemini Helium, Flow 200 créditos, 400 GB, Gemini Notebook 5× |
   | Google AI Pro | R$ 96,99 | 4× o padrão | Gemini Neon, Antigravity, AI Studio com limites ampliados, 5 TB |
   | Google AI Ultra 5× | R$ 779,90 | 5× os limites do Pro | a partir de; Gemini Carbon/Neon, Antigravity, AI Studio, 20 TB |
   | Google AI Ultra 20× | R$ 999,90 | 20× os limites do Pro | 30 TB; mesmo nome “Google AI Ultra” |
   - A página diz: “Os planos Google AI Plus, Pro e Ultra estão disponíveis em mais de 150 países e territórios.” Brasil consta nas listas oficiais de Plus, Pro e Ultra em [Gemini Apps limits & feature availability](https://support.google.com/gemini/answer/16275805?hl=en) `[V]`.
   - **Atenção:** o preço do Ultra aparece como “A partir de: R$ 779,90 BRL / mês” e logo abaixo “R$ 779,90: limites 5x… / R$ 999,90: limites 20x…”. Não há indicação de que Plus/Pro sejam promoção; são preços de tabela na página.
6. **Privacidade de chats do Gemini Apps (Last updated: December 14, 2026)** `[V]` — [Gemini Apps Privacy Hub](https://support.google.com/gemini/answer/13594961?hl=en): o treinamento com chats depende do ajuste em Gemini History; mesmo com o ajuste desligado, chats são revisados por humanos para outros fins e retidos. Detalhes e citações no §4.
7. **AI Studio/Gemini API: termos efetivos em 23/03/2026** `[V]` — [Gemini API Additional Terms](https://ai.google.dev/gemini-api/terms): 18+, “not for consumer use”, e proibição de dados sensíveis/pessoais nos serviços gratuitos. Isso elimina a rota API gratuita para o tutor de TDAH.

---

## 3. Rotas de entrega, uma a uma

### (a) Gem compartilhado no app Gemini → **substituído por Skills**

**Status:** rota original **removida** para contas pessoais 18+ em 17/12/2026 `[V]` ([transição](https://support.google.com/gemini/answer/18560919?hl=en)). Respostas às perguntas do brief, com o que a documentação oficial ainda registra e o que mudou:

| Pergunta | Resposta | Evidência |
|---|---|---|
| Alguém consegue abrir um Gem compartilhado? | Antes: sim, por link público ou “qualquer pessoa com o link”, **sem login**; para usar o recurso era preciso estar logado. Hoje: **não**, Gems foram removidos para 18+ pessoais. | “Public: Anyone can search on Google and get access to your Gem, without signing in to their Google Account.” / “To use this feature, you must be signed in to Gemini Apps.” — [Share a Gem](https://support.google.com/gemini/answer/16504957?hl=en), página ainda no ar em 2026-12-23; remoção em [18560919](https://support.google.com/gemini/answer/18560919?hl=en) `[V]` |
| Free tier podia usar? | Sim, Gem era gratuito em todos os planos (a cota de chat é que variava). O sucessor Skills também aparece na tabela de recursos para “Without a Google AI plan”. | Tabela [16275805](https://support.google.com/gemini/answer/16275805?hl=en) (Skills em todos os planos) `[V]`; Gems em todos os planos era o comportamento pré-remoção `[E]` |
| Arquivos de conhecimento? | Sim, via “Knowledge”; **qualquer pessoa com acesso via o Gem e os arquivos**; arquivos só de dispositivo ou Google Drive podiam ser compartilhados; NotebookLM não podia ser fonte de Gem compartilhado. Skills: até 100 MB no total, até 100 arquivos, `SKILL.md` até 10 MB; Notebooks anexados **não** podem ser compartilhados; arquivos precisam ser compartilhados junto. | [Use Gems](https://support.google.com/gemini/answer/15146780?hl=en), [Share a Gem](https://support.google.com/gemini/answer/16504957?hl=en), [Create & manage skills](https://support.google.com/gemini/answer/17094296?hl=en), [Transfer skills](https://support.google.com/gemini/answer/18977944?hl=en) `[V]` |
| Memória entre chats? | O Gem em si não tinha memória entre chats documentada; memória é recurso da conta (“Memory”), separado, 18+, com Keep Activity ligado. O Skills também não “carrega” memória própria: instruções persistem, memória é da conta. | [Memory](https://support.google.com/gemini/answer/16598469?hl=en) `[V]`; ausência de memória no Gem/Skill é `[U]` (não há doc específico) |
| Mobile? | Gems criados na web apareciam no app mobile; Skills funcionam no app mobile, app Mac e web. **Compartilhar skill só na web.** | [Use Gems](https://support.google.com/gemini/answer/15146780?hl=en); [Create & manage skills](https://support.google.com/gemini/answer/17094296?hl=en) `[V]` |
| Abre no Canvas? | Não há integração documentada de Gem com Canvas; o sucessor Skills **não funciona** com Canvas, Deep Research nem Guided Learning. Fóruns relatam falha de Gem custom no Canvas (não é fonte de decisão). | “they do not yet work with features like Canvas and Deep Research.” / lista de ferramentas: “Canvas, Deep research, Guided learning” — [18560919](https://support.google.com/gemini/answer/18560919?hl=en) `[V]` |
| Limite de caracteres das instruções? | **O Google não publica limite de caracteres** para instruções de Gem/Skill. O número “~4.000 caracteres” circula em fontes terciárias, sem documento oficial; não usar como fato. Limites oficiais de Skill: `name` 64, `description` 1.024, `SKILL.md` 10 MB, 100 arquivos/100 MB. | [Transfer skills](https://support.google.com/gemini/answer/18977944?hl=en) `[V]`; ~4.000 `[E]/[U]` |

**Sucessor — Skills (o que é e como o aluno entra):**
- `[V]` “To create and use skills, you must: **Be 18 or over.** **Sign in to the Gemini app.**” — [Create & manage skills](https://support.google.com/gemini/answer/17094296?hl=en) (acesso 2026-12-23).
- `[V]` Skills funcionam em “Gemini mobile app, the Gemini app on Mac, and the Gemini web app at gemini.google.com”; são acionados por `/` (ou `@`) e também automaticamente; são “stackable”.
- `[V]` “Skills work with Keep Activity off, but features that require it, like Connected Apps, won't be available.” — logo, o aluno pode manter Keep Activity desligado e ainda usar a skill (mas sem Connected Apps).
- `[V]` **Compartilhamento:** “For now, you can only share and manage access to skills in the Gemini web app”; “A skill can only be shared by its owner and individuals with Editor access”; “For now, skills with a notebook attached can't be shared.” O dono digita o **e-mail** do destinatário (Viewer ou Editor), não há link público. O destinatário recebe e-mail, clica **Open**, depois **Add skill**; a skill chega **inativa** e precisa ser adicionada/ativada. `[V]`
- `[V]` **Limites:** 100 MB de arquivos totais, até 100 arquivos, `SKILL.md` até 10 MB; tipos não suportados incluem áudio, vídeo, `.doc/.xls/.ppt`, arquivos compactados, `.ts`, `.tsx`, `.sql`, etc. Scripts com acesso à internet ou chamadas de API externa são bloqueados.
- `[V]` **Não funciona com:** Canvas, Deep Research, Guided Learning, Create video, Create music (e “most default tools” de Gems).
- **Cliques do leigo (estimativa `[E]`):** via e-mail compartilhado: ~6 (abrir e-mail → Open → login Google se preciso → Add skill → abrir chat → digitar `/` ou `@` e escolher). Via upload de `SKILL.md`/zip: ~10–12 (baixar → Gemini → Customize → Skills → Create → Upload → selecionar → Create → usar).
- **Cota:** usa a cota do **próprio aluno** no Gemini Apps (Free/Plus/Pro/Ultra), não a do autor. O autor gasta a dele ao criar/testar. `[V]` pela tabela de planos e pelo desenho do recurso; não há “cota do criador” documentada para uso por terceiros.
- **Privacidade:** entra no Gemini Apps Privacy Notice (treinamento conforme ajuste; revisão humana; retenção). Ver §4.

**Veredito (a):** **Gem = falha (removido). Skills = aprovado `[V]` para 18+, com condição de compartilhamento por e-mail/upload (sem link público).** É a melhor rota para um tutor com persona e arquivos persistentes.

---

### (b) App do Gemini Canvas / Canvas compartilhado

**O que é:** Canvas é o espaço de edição do Gemini para docs, apps, slides e código; desde 2026 permite apps com recursos Gemini, dados entre usuários e persistência. `[V]` — [Create docs, apps & more with Canvas](https://support.google.com/gemini/answer/16047321?hl=en&co=GENIE.Platform%3DDesktop), [Canvas safety](https://support.google.com/gemini/answer/16419134?hl=en), [release notes](https://support.google.com/gemini/answer/17171264?hl=en) (acesso 2026-12-23).

- **Abertura:** `[V]` “To use this feature, you must be signed in to Gemini Apps.”; “To add AI to your app, you must be signed in to Gemini Apps and be 18 or over.”
- **Link compartilhado:** `[V]` “Canvas apps are shared through public links. Anyone with the public link to a multi-user app can view and edit all data associated with the app.”; “If the app will share data between users, the data is in a public database and can be seen or edited by anyone with a public link to the app.”; “Do not provide sensitive or private info in the app. Any info that you share with the app is visible to the app creator and may be visible to anyone else with the public link.” — [Canvas safety](https://support.google.com/gemini/answer/16419134?hl=en).
- **Privacidade (Privacy Hub, atualizado 14/12/2026):** `[V]` “When you interact with user-generated Canvas apps, anyone with the public link can see any data you share.”; “Google provides the option for Canvas apps to store user data persistently in Firebase. App creators could choose to use this option, but they could also store any interaction data from you in other locations (or not to store such data at all).”; “Once you share any data with a Canvas app, you do not have the option to delete it, but the app creator does.” — [Gemini Apps Privacy Hub](https://support.google.com/gemini/answer/13594961?hl=en).
- **Mobile:** `[V]` “Shared links only open in gemini.google.com. You can’t open shared Canvas content in the Gemini mobile app.”; copiar/editar Canvas compartilhado “isn’t available to users under 18”; o conteúdo compartilhado aberto fica no Gemini Apps Activity de quem abre, se Keep Activity estiver ligado. — [16047321](https://support.google.com/gemini/answer/16047321?hl=en).
- **Persistência:** `[V]` “Changes in Canvas are auto-saved.”; apps podem “Save data across sessions and devices” e “Share data between users”; Firestore é criado pelo Gemini Apps para apps que precisam de persistência, mas o criador pode usar outro armazenamento. `[V]`.
- **Cota:** o **construtor** gasta a cota Gemini dele ao construir/editar (Canvas usa os mesmos limites de compute do Gemini Apps; a tabela de planos lista Canvas em Free, Plus, Pro, Ultra) `[V]`. **De quem é a cota quando o visitante usa os recursos “Gemini-powered” do app compartilhado: não documentado `[U]`.** Não testamos (exigiria login). Não afirmar que é a cota do criador nem a do visitante.
- **Idade:** 13+ (ou idade aplicável) para Gemini Apps em geral; 18+ para adicionar recursos de IA ao app e para copiar/editar Canvas compartilhado; “Create something based on a Canvas doc” não disponível para menores de 18. `[V]`.
- **Brasil:** disponível (Gemini Apps; lista de países). `[V]` — [Gemini Apps limits](https://support.google.com/gemini/answer/16275805?hl=en).
- **Cliques (estimativa `[E]`):** 3–5 para abrir o link e usar; se precisar login/copiar, +2–3; **mas só no navegador** (no celular, link compartilhado não abre no app).

**Veredito (b):** **falha como rota principal** para dados de TDAH: link público, dados multi-usuário visíveis/editáveis por qualquer um com o link, criador vê o que for compartilhado, sem opção de o usuário apagar, e link não abre no app mobile. Tecnicamente possível, mas o risco de privacidade e a experiência mobile matam. `[V]` para os fatos; cota do visitante `[U]`.

---

### (c) Apps do Google AI Studio (Build) compartilhados por link

**O que é:** Build mode do AI Studio gera app web full-stack (React + Node) ou app Android nativo; “The Antigravity Agent” é o agente de código por trás. `[V]` — [Build apps in Google AI Studio](https://aistudio.google.com/docs/aistudio-build-mode.md) (acesso 2026-12-23).

- **Compartilhar:** `[V]` “You can share your creations with others to collaborate or showcase your work. When sharing, API calls count toward your usage limits. If you use paid models, costs may apply.”; “By default your app is private. You can share your app with other users to let them use it. Users you share your app with can see its code and fork it for their own purposes. If you share your app with edit permission, the other users can edit the code of your app.” — [Build mode](https://aistudio.google.com/docs/aistudio-build-mode.md).
- **Cota:** `[V]` chamadas de API do app compartilhado contam para os **limites de uso do dono do app** (a chave de API do criador é segredo server-side; “When you share your app, other users can use it, but they cannot see your API key.”). **O plano Google AI Pro/Ultra do criador não cobre apps externos:** “Your AI Studio subscription quota applies inside the Google AI Studio web interface.”; “Agent access: Google AI plans do not include subscription quota for agents… These features require a paid API key.” — [Google AI plans in AI Studio](https://aistudio.google.com/docs/google-ai-plans.md?hl=en). Ou seja: o app compartilhado roda na chave/cota de API do criador (free tier ou pagada), não na cota AI Studio do criador nem na conta do aluno.
- **Free tier:** `[V]` preços “Free of charge” para Gemini 4 Hydrogen, Helium, 3.8 Flash etc.; “Used to improve our products: Yes” no Free Tier e “No” no Paid Tier; Carbon/Neon “Not available” no Free tier. — [Gemini API pricing](https://ai.google.dev/gemini-api/docs/pricing) (acesso 2026-12-23). Limites numéricos de RPM/RPD não são publicados na página de rate limits; ver §3g.
- **Termos (fatais para o caso):** `[V]` “You must be 18 years of age or older to use the APIs. You also will not use the Services as part of a website, application, or other service (collectively, "API Clients") that is directed towards or is likely to be accessed by individuals under the age of 18.”; “Use of Google AI Studio and Gemini API is for developers building with Google AI models for professional or business purposes, not for consumer use.”; “**Do not submit sensitive, confidential, or personal information to the Unpaid Services.**” — [Gemini API Additional Terms](https://ai.google.dev/gemini-api/terms), Effective March 23, 2026.
- **Dados no grátis:** `[V]` “When you use Unpaid Services, including, for example, Google AI Studio and the unpaid quota on Gemini API, Google uses the content you submit to the Services and any generated responses to provide, improve, and develop Google products and services and machine learning technologies…”; “To help with quality and improve our products, human reviewers may read, annotate, and process your API input and output.” — [Additional Terms §Unpaid Services](https://ai.google.dev/gemini-api/terms).
- **Publicação:** `[V]` Build docs dizem que o Starter Tier publica até 10 apps em `.ai.studio` sem billing; a página [Google One benefit restrictions](https://support.google.com/googleone/answer/16105039?hl=en) diz que “Publishing apps developed using the Build feature requires Cloud Run with a Google Cloud Platform (GCP) project and a paid Gemini API key.” Há **conflito entre páginas oficiais**; a doc de Build é mais específica e recente, mas o ponto decisivo (termos de consumidor e dados) não muda. `[V]` para o conflito; ver §7.
- **Login do visitante:** não documentado se o link compartilhado exige conta Google; `[U]`. O app pode ter Firebase Auth (Google Sign-In, e-mail/senha, anônimo no Starter Tier), mas isso é escolha do criador. `[V]` para as opções de Auth.
- **Mobile:** app web compartilhado abre em navegador móvel; Build também gera app Android nativo (Kotlin/Compose) para instalar via ADB/Play internal testing, mas isso não é “link compartilhado”. `[V]`.
- **Cliques (estimativa `[E]`):** 2–4 para abrir o link e usar, se o app não pedir login; mas o custo/risco está no criador.

**Veredito (c):** **falha** para o tutor de TDAH vendido/distribuído a consumidores: os termos dizem 18+ e “not for consumer use”, e o free tier proíbe dados sensíveis/pessoais e usa o conteúdo para treinar com revisão humana. Um app pago com chave paga reduz o risco de treinamento, mas ainda esbarra em “not for consumer use”, custo por token e 18+. `[V]`.

---

### (d) Antigravity desktop com skill ou plugin

**O que é:** Google Antigravity App é o app desktop agente (Windows 10 64-bit/11, macOS 13+, Linux) com interface “Knowledge Work” ou “Software Engineering”, projetos/pastas, skills e plugins. `[V]` — [Get started](https://antigravity.google/docs/getting-started), [Plans](https://antigravity.google/docs/plans), [Skills](https://antigravity.google/docs/skills), [Plugins](https://antigravity.google/docs/plugins) (acesso 2026-12-23).

- **Instalação Windows:** baixar `Antigravity-x64.exe` (ou ARM64), executar o instalador e seguir o wizard; requisito Windows 10 64-bit ou Windows 11. `[V]` — [Get started §Antigravity App](https://antigravity.google/docs/getting-started).
- **Login:** abrir o app → **Sign in** → OAuth no navegador com conta Google pessoal (Free/Pro/Ultra; a página de planos inclui Free e Plus; a página de autenticação lista “Free, Pro, or Ultra” — pequena inconsistência) → escolher papel (ex.: **Knowledge Work**) → confirmar **Terms & Data Use**. `[V]` — [Authenticate](https://antigravity.google/docs/install), [Get started](https://antigravity.google/docs/getting-started).
- **Skill:** pasta com `SKILL.md` (frontmatter YAML com `name`, `description`); caminhos globais `~/.gemini/config/skills/<skill>/` (compartilhado App/CLI/IDE) ou `~/.agents/skills/<skill>/`; no app, invocar por `/<skill-name>` ou automático. `[V]` — [Skills](https://antigravity.google/docs/skills). Limites: 24 KB de corpo pré-carregado, 800 linhas/45 KiB por leitura, orçamento agregado de 20.000 tokens para customizações ativas. `[V]`.
- **Plugin:** empacota skills + MCP servers + agentes/subagentes + regras + hooks + sidecars; instala pelo Marketplace, GitHub ou pasta local; no App: **Plugins** → Marketplace → Add; ou pasta em `~/.gemini/config/plugins/`. `[V]` — [Plugins](https://antigravity.google/docs/plugins).
- **Cota:** usa a cota Antigravity do **próprio aluno** (Free/Plus: quota semanal; Pro/Ultra: quotas maiores, janela de 5h + semanal; modelos compartilham a cota Gemini). `[V]` — [Plans](https://antigravity.google/docs/plans). Números exatos não são publicados (dependem de capacidade) `[U]`.
- **Idade/Brasil/língua:** 18+; Brasil consta na lista de países; “Available in English for prompts and instructions” (Google One restrictions). `[V]` — [FAQ](https://antigravity.google/docs/faq), [Google One restrictions](https://support.google.com/googleone/answer/16105039?hl=en).
- **Privacidade:** consumidor: Interactions usados para avaliar/desenvolver/melhorar produtos e ML; funcionários/contratados podem acessar; dá para mudar preferência em Settings. `[V]` — [Antigravity Terms](https://antigravity.google/terms), §5 (citado em §3e).
- **Cliques (estimativa `[E]`):** 15–25+ (baixar, instalar, OAuth, escolher papel, criar projeto, colocar skill na pasta certa, abrir chat e invocar). Não é “abrir link”.

**Veredito (d):** **tecnicamente possível e permitido**, mas **falha como entrega a leigo**: instalação desktop, OAuth, estrutura de projeto/skill, 18+, inglês e treinamento com dados do consumidor por padrão. Serve para o autor preparar/testar o tutor, não para o aluno final.

---

### (e) Antigravity CLI (`agy`) como motor sob uma casca desktop local

**Permissão — citação verbatim do FAQ** ([Antigravity FAQ](https://antigravity.google/docs/faq), acesso 2026-12-23; página sem data visível) `[V]`:

> “Under our Terms of Service, you may not use Antigravity entitlements or credentials (such as OAuth tokens) directly inside third-party software, tools, or services outside the official Antigravity runtime. You also may not modify or bypass the Antigravity runtime, repurpose the Antigravity harness as a raw model proxy for an external agent loop or inference backend, or share, pool, or resell individual entitlements across multiple users.
>
> Running the unmodified Antigravity harness through its supported interfaces is permitted—including wrapping it with a third-party UI (for example, via Agent Client Protocol), calling it as a tool or subagent from another harness, using the Antigravity CLI in headless mode, or configuring it through supported customization and extension mechanisms (such as custom agents, MCP servers, skills, rules, hooks, plugins, or supported prompt extensions).
>
> Violations may result in suspension of your Antigravity access with an appeal path for re-enablement, and have no impact on your broader Google account.”

**Pergunta específica do FAQ sobre headless** `[V]`:

> “Yes, running the unmodified Antigravity CLI in headless mode (`agy -p`)—including calling it as a tool or subagent from another harness—is permitted under our Terms of Service. However, repurposing the Antigravity harness as a raw model proxy for an external agent loop or sharing, pooling, or reselling individual entitlements across multiple users is not permitted.”

**Termos Adicionais — item 6 verbatim** ([Google Antigravity Additional Terms of Service](https://antigravity.google/terms), acesso 2026-12-23; página sem data visível) `[V]`:

> “6. Do not abuse, harm, interfere with, or disrupt the Service. This includes, but is not limited to: (a) using entitlements or credentials (such as OAuth tokens) provided by the Antigravity service directly within third-party software, tools, or services outside the official Antigravity runtime; (b) modifying or bypassing the Antigravity runtime, or repurposing the Antigravity harness to act as a raw model proxy for an external agent loop or inference backend; or (c) sharing, pooling, or reselling individual entitlements across multiple users. However, running the unmodified Antigravity harness through its supported interfaces—such as wrapping it with a third-party user interface (e.g., via agent client protocol), calling it as a tool or subagent from another harness, using the Antigravity CLI in headless mode, or configuring it through supported customization and extension mechanisms (such as custom agents, MCP servers, skills, rules, hooks, plugins, or supported prompt extensions)—is permitted. Violations may result in suspension of your Antigravity access with an appeal path for re-enablement. This will have no impact on your broader Google account.”

**O que uma GUI de terceiros PODE fazer (precisamente):**
1. Ser uma **casca/interface** que executa o **harness não modificado** do Antigravity e fala com ele por interface suportada: **ACP** (`agy acp`, JSON-RPC em stdin/stdout), **headless** (`agy -p`), ou como ferramenta/subagente de outro harness. `[V]` FAQ/Termos.
2. Chamar `agy` como subprocesso e exibir a conversa, desde que o próprio harness continue cuidando de autenticação, ferramentas, permissões e cota. `[V]` pelo desenho do ACP.
3. Configurar o agente por mecanismos suportados: custom agents, MCP servers, skills, rules, hooks, plugins, prompt extensions. `[V]`.
4. O próprio Google cita **T3 Code** como exemplo de app que “runs the official Google Antigravity runtime over the Agent Client Protocol (ACP)” e usa os limites Antigravity via login integrado. `[V]` — [Use your Google AI Ultra plan in eligible coding agents](https://aistudio.google.com/docs/google-ai-plan-in-other-apps.md).

**O que NÃO pode:**
1. Usar entitlements/credenciais do Antigravity (ex.: tokens OAuth) **diretamente** dentro de software de terceiros fora do runtime oficial — ou seja, a casca não pode ler o token do keyring e chamar a API do Gemini por conta própria. `[V]` Termos 6(a).
2. Modificar ou contornar o runtime do Antigravity. `[V]` 6(b).
3. Reaproveitar o harness como **proxy de modelo bruto** para loop de agente externo ou backend de inferência (ex.: interceptar chamadas, trocar o modelo, usar `agy` só como API de completions). `[V]` 6(b).
4. Compartilhar, agrupar ou revender entitlements individuais entre usuários. `[V]` 6(c).
5. Usar o plano Ultra em apps não listados no piloto de terceiros, plugins não oficiais ou proxies — “may result in permanent loss of access to this feature.” `[V]` — [Google AI Ultra em apps de terceiros](https://aistudio.google.com/docs/google-ai-plan-in-other-apps.md). (Esse piloto é separado do ACP e termina em **09/01/2027**; só Ultra; apenas 7 apps listados: Amp, fx, Hermes Agent, omp, OpenClaw, OpenCode, Pi.)
6. Se usar modelos de terceiros como modelo principal (ex.: Claude), valem os termos do provedor. `[V]` Termos item 8.

**Consequência:** violação pode suspender o acesso ao Antigravity com apelo, sem afetar a conta Google ampla. `[V]` FAQ/Termos 6.

**Interfaces não interativas / ACP / SDK (detalhes técnicos):**

| Interface | Como funciona | Autenticação | Observações |
|---|---|---|---|
| **Headless `agy -p`** | `agy -p "prompt"` (aliases `--print`, `--prompt`); saída `text` (default), `json` (envelope com `response`, `usage`, `conversation_id`, `status`) ou `stream-json` (NDJSON); `--json-schema` para saída estruturada; `--continue`/`-c` e `--conversation <id>` retomam; `--input-format stream-json` mantém sessão contínua por stdin/stdout; `--print-timeout`, `--model`, `--effort`, `--agent`, `--sandbox`; `--dangerously-skip-permissions` (perigoso). | Usa credenciais em cache; **faça login interativo uma vez** antes. Sem terminal/CI e sem login: erro `authentication required`. Também aceita `GEMINI_API_KEY` com `modelProvider: "gemini"` (aí não usa conta Google). | `[V]` — [Headless mode](https://antigravity.google/docs/cli/headless), [Authenticate](https://antigravity.google/docs/install). Por padrão, ferramentas que pediriam aprovação são *soft-denied* no headless; `auto` mode é o default quando disponível. |
| **ACP `agy acp`** | `agy acp [flags]` inicia servidor Agent Client Protocol; o editor/app inicia como subprocesso e fala JSON-RPC por stdin/stdout; o agente, ferramentas, login e settings vêm do Antigravity CLI. Exemplo de registro: `"command": "agy", "args": ["acp"]`. | Login interativo `agy` ou `agy acp --login` para conta Google pessoal; reusa credenciais em cache. | `[V]` — [ACP server](https://antigravity.google/docs/cli/acp). |
| **SDK `google-antigravity`** | Biblioteca Python 3.10+ (v0.1.24, Alpha, Apache-2.0) que embute o loop do agente e o runtime `localharness`; API assíncrona (`Agent`, `LocalAgentConfig`, `agent.chat(...)`), ferramentas, MCP, subagentes, sessões. | **Não aceita login de plano Google AI.** Autentica por `GEMINI_API_KEY` (Gemini Developer API), Vertex/Gemini Platform API (Express ou ADC) ou modelos locais (LiteRT/Ollama/LM Studio/vLLM). | `[V]` — [SDK overview](https://antigravity.google/docs/sdk/overview), [Authenticate](https://antigravity.google/docs/install). Logo, **não serve** para usar a cota Plus/Pro/Ultra do aluno; serve para uma casca que use chave de API paga (outra rota/custo). |

**Windows — instalação e login do CLI (passo a passo):**
1. `[V]` **PowerShell:** `irm https://antigravity.google/cli/install.ps1 | iex` — binário em `C:\Users\<username>\AppData\Local\agy\bin`. **CMD:** `curl -fsSL https://antigravity.google/cli/install.cmd -o install.cmd && install.cmd && del install.cmd`. — [Get started §CLI](https://antigravity.google/docs/getting-started).
2. `[V]` Abrir novo terminal e verificar: `agy --version`.
3. `[V]` Primeira execução interativa: escolher esquema de cor, modo de renderização e confirmar **workspace trust**.
4. `[V]` Login: `agy` → **Continue with Google** → escolher plano pessoal (Free/Plus/Pro/Ultra) → concluir OAuth no navegador. Alternativas: `agy login` (abre navegador), `agy login --no-browser` (imprime URL e pede código; para headless/SSH), `agy login --status` (sai 0 se logado, 1 se não). — [Authenticate §CLI](https://antigravity.google/docs/install).
5. `[V]` Headless depois: `agy -p "..."`; para sessão contínua: `agy --input-format stream-json --output-format stream-json` e enviar linhas `{"event":"user","message":{"content":"..."}}`. — [Headless](https://antigravity.google/docs/cli/headless).
6. `[V]` API key (sem conta): `settings.json` com `{"modelProvider":"gemini"}`, `$env:GEMINI_API_KEY="..."`, `agy`; header mostra “Gemini API key”. — [Authenticate §Using a Gemini API key](https://antigravity.google/docs/install).

**Cota, idade, Brasil e privacidade da rota (e):**
- Cota: **do próprio aluno** (conta Antigravity; Free/Plus semanal; Pro/Ultra 5h + semanal; modelos compartilham a cota Gemini). `[V]` — [Plans](https://antigravity.google/docs/plans). Se a casca usar API key, a cota é da chave (não do plano).
- Idade: **18+**; Brasil disponível; prompts/instruções em inglês. `[V]` — [FAQ](https://antigravity.google/docs/faq), [Google One restrictions](https://support.google.com/googleone/answer/16105039?hl=en).
- Dados: no consumidor, Interactions são usados para melhorar produtos/ML e podem ser vistos por funcionários/contratados; opt-out em Settings. `[V]` — Termos item 5:
  > “**We use Interactions to evaluate, develop, and improve Google and Alphabet research, products, services and machine learning technologies.** Interactions are collected and used in accordance with this Agreement and the Privacy Policy. Google employees and contractors may access, view, review and use Interactions. Please don’t submit confidential information or any data you wouldn’t want a reviewer to see or Google to use to improve our products, services and machine-learning technologies. If you don’t want your Interactions used in this way, navigate to settings to change your preference on how such data is used.”
- **Cliques (estimativa `[E]`):** 25–40+ (instalar CLI, aceitar trust, OAuth no navegador, instalar/abrir a casca, apontar para `agy`, escolher skill, conversar). Para um leigo, é a rota mais pesada.

**Veredito (e):** **permitida `[V]`** (harness não modificado via ACP/headless; T3 Code é exemplo oficial), **mas não recomendada como entrega principal**: 18+, instalação/OAuth, casca própria para manter, prompts em inglês, dados de consumidor usados para treinamento por padrão e cota compartilhada. É a **frontier** se o objetivo for uma experiência 100% própria com a cota do aluno — desde que a casca seja só UI sobre ACP/`agy -p`, sem tocar em tokens nem virar proxy.

**Antigravity Mobile (vizinho promovido):** `[V]` app nativo Android 14+ / iOS 26+ disponível no Brasil (fora EEA/UK/CH), todas as contas pessoais (Free/Plus/Pro/Ultra), com Remote Agents na nuvem e Remote Control de desktop/CLI; skills configuradas no ambiente Cloud ou no host pareado carregam e podem ser invocadas por `/`. — [Mobile overview](https://antigravity.google/docs/mobile/overview), [Skills](https://antigravity.google/docs/skills). Ainda é dashboard de agente, 18+, e exige Android 14+/iOS 26+; não resolve o atrito de um leigo.

---

### (f) Gemini CLI — status atual e login de assinatura

**Status:** **não serve** para free, Google AI Plus, Pro ou Ultra. `[V]` — [README oficial](https://github.com/google-gemini/gemini-cli), acesso 2026-12-23:

> “**Enterprise Code Assist only:** Designed for **Gemini Code Assist Standard / Enterprise** licenses and **Code Assist for GitHub** on Google Cloud (your access remains unchanged).”
> “**No free tier or Google AI plans:** Free individual access and **Google AI Pro / Ultra** (Google One) moved to [Antigravity CLI](https://antigravity.google/product/antigravity-cli) on June 18, 2026 (transition post).”
> “**Not optimized for Gemini 4+:** Not tuned for the **Gemini 4** series …”

**O que aconteceu com o login de assinatura:** `[V]` o anúncio oficial de 19/05/2026 ([discussion #27274](https://github.com/google-gemini/gemini-cli/discussions/27274)) diz:

> “**Changes to Google AI Pro, Ultra, and free tier:** On June 18, 2026, Gemini CLI will stop serving requests for Google AI Pro and Ultra, as well as those using it free of charge. These tiers are now supported via Antigravity CLI. This change also applies to those using Gemini CLI via Gemini Code Assist IDE extensions and Gemini Code Assist on GitHub.”
> “**Enterprise access remains unchanged:** If your organization uses Gemini CLI or our IDE extensions via a Gemini Code Assist Standard or Enterprise license, or through Google Cloud, your access remains fully supported. Gemini CLI will also remain accessible via paid Gemini and Gemini Enterprise Agent Platform API keys.”

`[V]` A página oficial de depreciações ([Gemini Code Assist feature deprecations](https://developers.google.com/gemini-code-assist/docs/deprecations)) registra “Gemini Code Assist consumer accounts | May 18, 2026 | Jun 18, 2026 | After June 18, 2026, Gemini Code Assist IDE extensions and Gemini CLI will stop serving requests for Google AI Pro and Ultra, as well as for Gemini Code Assist for individuals.” Também: novas assinaturas Standard/Enterprise pararam em 09/10/2026; renovação anual termina em 31/01/2027 e mensal em 31/12/2027 — ou seja, o próprio produto enterprise está em sunset.

**Veredito (f):** **falha** para o público-alvo. Só faria sentido com licença enterprise ou chave de API paga (e aí recaem os problemas de custo/termos da rota g). O caminho para conta pessoal é migrar para `agy`.

---

### (g) Gemini API key (free tier e pago)

**Termos (decisivos):** `[V]` — [Gemini API Additional Terms](https://ai.google.dev/gemini-api/terms), Effective March 23, 2026:
- Idade: “You must be 18 years of age or older to use the APIs. You also will not use the Services as part of a website, application, or other service (collectively, "API Clients") that is directed towards or is likely to be accessed by individuals under the age of 18.”
- Finalidade: “Use of Google AI Studio and Gemini API is for developers building with Google AI models for professional or business purposes, not for consumer use.”
- Dados no grátis: “When you use Unpaid Services, including, for example, Google AI Studio and the unpaid quota on Gemini API, Google uses the content you submit to the Services and any generated responses to provide, improve, and develop Google products and services and machine learning technologies…”; “human reviewers may read, annotate, and process your API input and output.”; “**Do not submit sensitive, confidential, or personal information to the Unpaid Services.**”
- Pago: “When you use Paid Services, including, for example, the paid quota of the Gemini API, Google doesn't use your prompts … or responses to improve our products, and will process your prompts and responses in accordance with the Data Processing Addendum…”; “Google logs prompts and responses for a limited period of time, solely for detecting and preventing violations of the Prohibited Use Policy…”. `[V]`.
- **Atenção:** “Do not rely on the Services for medical, mental health, legal, financial, or other professional advice.” `[V]` — Additional Terms, Disclaimers.

**Free tier hoje (2026-12-23):**
- `[V]` A página de preços lista “Free of charge” para modelos como Gemini 4 Hydrogen, Gemini Helium, Gemini 3.8 Flash; “Used to improve our products: Yes”; Carbon e Neon “Not available” no Free tier. — [Gemini API pricing](https://ai.google.dev/gemini-api/docs/pricing); [Gemini 4 Hydrogen](https://ai.google.dev/gemini-api/docs/models/gemini-4-hydrogen).
- `[V]` A página de rate limits **não publica** os números de RPM/RPD/TPM dos modelos de texto; manda consultar o dashboard autenticado do AI Studio (“View your active rate limits in AI Studio”) e diz que limites “are not guaranteed and actual capacity may vary”. — [Rate limits](https://ai.google.dev/gemini-api/docs/rate-limits).
- `[E]` Post do fórum oficial de desenvolvedores Google (14/12/2026) reporta, para `gemini-4-hydrogen` no Free Tier: **5 RPM / 20 RPD / 250K TPM**; outro post de 2026 mostra o mesmo (RPM 0/5, TPM 0/250K, RPD 0/20). É **evidência secundária** (fórum), não verificada em doc oficial; usar só como ordem de grandeza. — [discuss.ai.google.dev #212080](https://discuss.ai.google.dev/t/bug-polling-get-interactions-id-wrongly-counts-against-model-rpm-rpd-limits/212080).
- `[V]` Free tier exige projeto ativo; alguns projetos exigem verificação (QR code com Android/iPhone) e o Starter Tier não está disponível para Workspace, contas com billing ativo/antigo ou sem histórico suficiente. — [Troubleshoot AI Studio](https://aistudio.google.com/docs/troubleshoot-ai-studio.md), [Rate limits §Usage tiers](https://ai.google.dev/gemini-api/docs/rate-limits).

**Preço pago (USD, por 1M tokens, acessado 2026-12-23)** `[V]` — [Gemini API pricing](https://ai.google.dev/gemini-api/docs/pricing):
| Modelo | Input pago | Output pago | Free tier |
|---|---:|---:|---|
| Gemini 4 Hydrogen | US$ 1,50 | US$ 7,50 | grátis (com treinamento) |
| Gemini 4 Neon | US$ 3,00 | US$ 15,00 | não disponível |
| Gemini 4 Carbon | US$ 4,00 | US$ 20,00 | não disponível |
| Gemini 3.8 Flash | US$ 0,75 até 31/12/2026; US$ 1,50 a partir de 01/01/2027 | US$ 3,75 até 31/12/2026; US$ 7,50 a partir de 01/01/2027 | grátis (com treinamento) |
- `[V]` Não há preço em BRL na página oficial da API; é USD. O plano Google AI Pro dá **US$ 10/mês** em créditos Google Cloud e o Ultra **US$ 40/mês** (Ultra 5×) ou **US$ 100/mês** (Ultra 20×), mas para reivindicar exige conta de billing/prepay (mínimo tipicamente US$ 5) e só o titular principal; Plus não é elegível. — [Google AI plans in AI Studio](https://aistudio.google.com/docs/google-ai-plans.md?hl=en).
- `[V]` Brasil está na lista de regiões disponíveis do Gemini API/AI Studio. — [Available regions](https://ai.google.dev/gemini-api/docs/available-regions).

**Veredito (g):** **free tier = falha** para o tutor de TDAH (18+, “not for consumer use”, proibição de dados sensíveis/pessoais, treinamento e revisão humana). **Pago = tecnicamente possível**, mas custo por token, 18+, “not for consumer use” e necessidade de backend/gestão de chave; não é “usar o plano Google AI do aluno”. A cota grátis (≈20 req/dia [E]) é ainda insuficiente para uso diário de um aluno.

---

### (h) NotebookLM → Gemini Notebook compartilhado

**Status/nome:** `[V]` “We’re renaming NotebookLM to Gemini Notebook” — [Google Blog, 16/07/2026](https://blog.google/innovation-and-ai/products/gemini-notebook/notebooklm-gemini-notebook). O domínio agora é `notebook.google.com` (a página antiga do Help Center redireciona para `/gemininotebook`). Acesso 2026-12-23.

- **O que é:** assistente de pesquisa que responde com base nas fontes do notebook (PDFs, sites, YouTube, áudio, Docs, Slides), com citações, e gera study guides, briefings, audio overviews, mind maps, quizzes, flashcards, relatórios etc. `[V]` — [Learn about Gemini Notebook](https://support.google.com/gemininotebook/answer/16164461?hl=en).
- **Compartilhamento:** `[V]` “You can make your notebook publicly searchable or share a link with anyone with a Google Account.”; “Share your link with anyone with a Google Account.”; “Notebooks shared with anyone with a link can appear on others’ shared notebooks pages, but do not appear in public search results.”; “Only notebook owners and editors can generate a public share link.” — [Use public notebooks](https://support.google.com/gemininotebook/answer/16322204?hl=en). O visitante precisa estar logado em uma Conta Google; “Anyone with a link” e “Public” são opções de acesso.
- **O que o visitante pode fazer:** `[V]` “You can interact with a public notebook by asking it questions or viewing content generated by owners or editors, such as audio overviews, FAQs, or briefing documents.”; “As a viewer, you can read the original sources, ask questions about them in chat mode, or consume pre-formatted artifacts like Audio Overviews or Study Guides.”; “You cannot add your own sources or generate your own artifacts.” (salvo se fizer cópia, quando permitido). — [16322204](https://support.google.com/gemininotebook/answer/16322204?hl=en).
- **Cota:** `[V]` “Gemini Notebook has compute-based usage limits… quota refreshes every 5 hours until you reach your weekly limit”; limites: sem plano = padrão; AI Plus = 2×; AI Pro = 4×; AI Ultra = 5× ou 20× os limites do AI Pro. — [Manage your Gemini Notebook usage limits](https://support.google.com/gemininotebook/answer/17670842?hl=en).
- **Compartilhar muda a cota de quem?** `[V]` “Sharing a notebook does not change limits for any collaborator.”; “Sharing a notebook does not change the source limit for any collaborator.” — [Learn about Gemini Notebook’s plans](https://support.google.com/gemininotebook/answer/16213268?hl=en). Ou seja, **cada colaborador usa a própria cota**; o dono não paga a conta dos outros.
- **Limites de fontes:** `[V]` sem plano: 100 notebooks/usuário, 50 fontes/notebook; Plus: 200/100; Pro: 500/300; Ultra: 500/500 (20 TB) ou 500/600 (30 TB); notas 500–600/notebook. `[V]` — [16213268](https://support.google.com/gemininotebook/answer/16213268?hl=en).
- **Idade:** `[V]` “available in browser to all users above the age of consent (or applicable in your country)”; “stricter content policies… users under 18. Certain features may only be available to users over 18.” — [16164461](https://support.google.com/gemininotebook/answer/16164461?hl=en). A página [Google One restrictions](https://support.google.com/googleone/answer/16105039?hl=en) resume: “Available to users 13 years of age or older.” (Brasil: 13+). Alguns recursos (ex.: gerar sites) são 18+ `[V]` — [Blog 16/11/2026](https://blog.google/innovation-and-ai/products/gemini-notebook/interactive-sites/).
- **Brasil:** `[V]` Brasil consta na lista de países suportados. `[V]` — [16164461](https://support.google.com/gemininotebook/answer/16164461?hl=en).
- **Mobile:** `[V]` há app mobile (Android/iOS); a página de planos tem abas Desktop/Android/iOS. `[V]` — [16213268](https://support.google.com/gemininotebook/answer/16213268?hl=en).
- **Privacidade:** `[V]` “Your data is protected, and is not used to train Gemini Notebook unless you provide feedback.”; “The content in Gemini Notebook will not be used to directly train our foundational AI models, unless you choose to provide feedback.”; feedback pode ser revisado por equipes treinadas e retido por até 3 anos, desconectado da conta; “Please help us by not including any confidential or sensitive information in your feedback.” — [Privacy and Terms of Use in Gemini Notebook](https://support.google.com/gemininotebook/answer/17004255?hl=en), [16164461](https://support.google.com/gemininotebook/answer/16164461?hl=en). Observação: o **Privacy Hub do Gemini Apps** diz que chats com Notebooks em Gemini são regidos pelo History do Gemini Apps e podem ser usados para melhorar o Gemini com revisão humana; são produtos distintos (Gemini Notebook standalone × Notebooks dentro do app Gemini). `[V]` — [Privacy Hub §Notebooks](https://support.google.com/gemini/answer/13594961?hl=en). Não confundir.
- **Cliques (estimativa `[E]`):** ~4–5 (abrir link → login Google → notebook → digitar pergunta; ou “Copy” se quiser editar).
- **Memória:** o notebook guarda fontes, notas, chat e artefatos dentro dele; **não** é memória pessoal entre notebooks. `[V]` pelo desenho; não há “Memory” do Gemini Apps documentada dentro do Gemini Notebook standalone.

**Veredito (h):** **aprovado `[V]`** como “tutor baseado em conteúdo” de baixo atrito: grátis, 13+, mobile, Brasil, cota própria por aluno, dados não usados para treinar salvo feedback. Condições: o tutor é Q&A/estudo sobre fontes, não uma persona persistente; o link público expõe as fontes; o aluno precisa de conta Google; e não dá para o visitante adicionar as próprias fontes sem copiar (quando permitido). É a **segunda melhor rota** e a melhor para começar sem construir nada.

---

## 4. Temas transversais

### 4.1 Idade mínima e disponibilidade no Brasil

| Rota / produto | Idade mínima | Brasil? | Observação |
|---|---|---|---|
| App Gemini (base, free/Plus/Pro/Ultra) | 13+ ou idade aplicável (Brasil: 13+) | Sim | [Gemini Apps limits](https://support.google.com/gemini/answer/16275805?hl=en); [Google Account age](https://support.google.com/accounts/answer/1350409?hl=en) `[V]` |
| Gems (legado) | 13+ ou idade aplicável | Sim (até a remoção) | [Use Gems](https://support.google.com/gemini/answer/15146780?hl=en) `[V]`; removido para 18+ pessoais em 17/12/2026 |
| **Skills** | **18+** | Sim | [Create & manage skills](https://support.google.com/gemini/answer/17094296?hl=en) `[V]` |
| Canvas (uso geral) | 13+ (base Gemini Apps) | Sim | [Gemini Apps limits](https://support.google.com/gemini/answer/16275805?hl=en) `[V]` |
| Canvas — adicionar IA ao app / copiar Canvas compartilhado / criar a partir de doc | **18+** | Sim | [16047321](https://support.google.com/gemini/answer/16047321?hl=en) `[V]` |
| AI Studio / Build / Gemini API (grátis ou pago) | **18+**, e clientes não podem ser direcionados a menores | Sim | [Additional Terms](https://ai.google.dev/gemini-api/terms); [Troubleshoot AI Studio](https://aistudio.google.com/docs/troubleshoot-ai-studio.md); [Available regions](https://ai.google.dev/gemini-api/docs/available-regions) `[V]` |
| Antigravity App / CLI / Web / Mobile | **18+** | Sim (Mobile fora EEA/UK/CH) | [FAQ](https://antigravity.google/docs/faq), [Google One restrictions](https://support.google.com/googleone/answer/16105039?hl=en) `[V]` |
| Gemini CLI (enterprise/API) | Não declarada separadamente; API key exige 18+ | Sim (onde Code Assist/Cloud) | [README](https://github.com/google-gemini/gemini-cli); [Additional Terms](https://ai.google.dev/gemini-api/terms) `[V]` para API |
| Gemini Notebook (ex-NotebookLM) | Idade de consentimento/idade aplicável (Brasil: 13+); alguns recursos 18+ | Sim | [Learn about Gemini Notebook](https://support.google.com/gemininotebook/answer/16164461?hl=en); [Google One restrictions](https://support.google.com/googleone/answer/16105039?hl=en) `[V]` |
| Memory (personalização por chats passados) | **18+**, conta pessoal, Keep Activity ligado | Sim | [Memory](https://support.google.com/gemini/answer/16598469?hl=en) `[V]` |
| Guided Learning (tutor nativo do Gemini) | Base Gemini Apps (13+); recursos podem variar | Sim | [Use learning tools](https://support.google.com/gemini/answer/16448384?hl=en) `[V]` para existência; idade base `[V]` pela tabela de planos |

**Consequência para o brief:** se o aluno puder ser adolescente (13–17), **Skills, AI Studio, Antigravity e API estão fora**; só Gemini base (com supervisão/idade aplicável) e Gemini Notebook (13+, com recursos 18+ bloqueados) restam. Se o público é adulto 18+, Skills é viável.

### 4.2 Privacidade de chats — comparativo

| Produto | Treinamento com conteúdo | Revisão humana | Retenção | Fonte |
|---|---|---|---|---|
| **Gemini Apps** (free e planos AI) | Depende do ajuste em Gemini History: se **on**, “Google uses the content of your chats to train generative AI models”; se **off**, “Your future chats won’t be used to train generative AI models, unless you provide feedback.” Ainda assim, “Google uses your chats to respond to you and help protect Google, our users, and the public, including with help from human reviewers.” | Sim, “A subset of chats are reviewed by human reviewers (including Google’s trained service providers) to help improve Google services.” Chats revisados ficam até 3 anos, mesmo se você apagar depois. | Auto-delete padrão 18 meses (ajustável para 3, 36 ou indefinido); com History off, chats ficam ~2 meses; revisados até 3 anos. | [Privacy Hub, atualizado 14/12/2026](https://support.google.com/gemini/answer/13594961?hl=en) `[V]` |
| **Gemini Notebook** (standalone) | “Your data is protected, and is not used to train Gemini Notebook unless you provide feedback.” / “The content in Gemini Notebook will not be used to directly train our foundational AI models, unless you choose to provide feedback.” | Feedback é revisado por equipes treinadas; conteúdo normal não é revisado por humanos para treinamento (fora feedback). | Feedback e conteúdo associado: até 3 anos, desconectado da conta. | [Privacy and Terms](https://support.google.com/gemininotebook/answer/17004255?hl=en); [Learn](https://support.google.com/gemininotebook/answer/16164461?hl=en) `[V]` |
| **AI Studio / Gemini API — Free tier** | “Google uses the content you submit … and any generated responses to provide, improve, and develop Google products and services and machine learning technologies”; “human reviewers may read, annotate, and process your API input and output”; “**Do not submit sensitive, confidential, or personal information to the Unpaid Services.**” | Sim | Não detalhada nesta seção; logs de billing-enabled têm retenção de 55 dias por padrão, mas free tier é “Unpaid”. | [Additional Terms](https://ai.google.dev/gemini-api/terms); [Logs policy](https://ai.google.dev/gemini-api/docs/logs-policy) `[V]` |
| **AI Studio / Gemini API — Paid** | “Google doesn't use your prompts … or responses to improve our products”; processa conforme DPA; logs limitados para abuso/segurança. | Acesso para detectar violações da PUP; não para treinar. | Logs de API (billing-enabled) até 55 dias por padrão, ajustável para 7/14/28/55; “solely for detecting and preventing violations”. | [Additional Terms §Paid](https://ai.google.dev/gemini-api/terms); [Logs policy](https://ai.google.dev/gemini-api/docs/logs-policy) `[V]` |
| **Antigravity — consumidor** | “We use Interactions to evaluate, develop, and improve Google and Alphabet research, products, services and machine learning technologies.” Funcionários/contratados podem acessar; opt-out em Settings. Modelos de terceiros (ex.: Anthropic) exigem telemetria e têm retenção de segurança de 30 dias. | Sim, “Google employees and contractors may access, view, review and use Interactions.” | Interações armazenadas; podem ser apagadas mediante solicitação; retenção de modelos de terceiros 30 dias. | [Antigravity Terms](https://antigravity.google/terms) §3, §5 `[V]` |
| **Antigravity — Team/Workspace** | Por padrão, “we will not use your Interactions to evaluate, develop, and improve … by default”; telemetria off ainda usa dados para prestar o serviço/segurança. | Não para treinamento por padrão. | Conforme acordo aplicável. | [Antigravity Terms](https://antigravity.google/terms) §5 `[V]` |
| **Canvas apps** | Regidos pelo Gemini Apps; dados compartilhados com o app podem ser vistos pelo criador e por qualquer um com o link público; criador pode armazenar onde quiser. | Revisão humana do Gemini Apps conforme ajuste; criador vê o conteúdo compartilhado. | Usuário não pode apagar dados compartilhados com o app; criador pode. | [Privacy Hub §Canvas](https://support.google.com/gemini/answer/13594961?hl=en) `[V]` |

**Leitura para o tutor:** nos produtos de consumo (Gemini Apps, Antigravity consumidor), **o padrão técnico é o conteúdo poder ser usado para treinamento/revisão**, a menos que o aluno mude o ajuste; e mesmo com o ajuste desligado, revisão humana para segurança permanece. Para dados de TDAH, a recomendação é: (1) não pedir diagnóstico nem detalhes clínicos; (2) orientar o aluno a desligar treinamento em Gemini History e/ou usar chat temporário; (3) não usar free tier de API/AI Studio; (4) preferir Gemini Notebook para conteúdo sensível de estudo, pois o conteúdo não é usado para treinar salvo feedback. Ainda assim, **não há garantia de que o aluno não digite dados de saúde** — daí a importância da LGPD (§4.3).

### 4.3 LGPD: diagnóstico de TDAH e deveres de quem distribui

**Base legal (texto oficial):** [Lei nº 13.709/2018 (LGPD), texto compilado](https://www.planalto.gov.br/ccivil_03/_ato2015-2018/2018/lei/l13709.htm) `[V]` (acesso 2026-12-23).

- **Dado de saúde é dado pessoal sensível.** Art. 5º, II:
  > “dado pessoal sensível: dado pessoal sobre origem racial ou étnica, convicção religiosa, opinião política, filiação a sindicato ou a organização de caráter religioso, filosófico ou político, **dado referente à saúde ou à vida sexual**, dado genético ou biométrico, quando vinculado a uma pessoa natural;”
  - Diagnóstico de TDAH, medicação, sintomas, relatório médico ou escolar entram em “dado referente à saúde”. `[V]` texto; `[E]` enquadramento.
- **Base legal para dados sensíveis é restrita.** Art. 11, I e II:
  > “Art. 11. O tratamento de dados pessoais sensíveis somente poderá ocorrer nas seguintes hipóteses: I - quando o titular ou seu responsável legal consentir, de forma específica e destacada, para finalidades específicas; II - sem fornecimento de consentimento do titular, nas hipóteses em que for indispensável para: … f) tutela da saúde, exclusivamente, em procedimento realizado por profissionais de saúde, serviços de saúde ou autoridade sanitária; …”
  - Um tutor de aprendizagem **não é** profissional/serviço de saúde; em regra, a hipótese “tutela da saúde” não se aplica. Interesse legítimo (art. 7º, IX) **não** é hipótese do art. 11. Logo, para o distribuidor tratar TDAH, a base realista é **consentimento específico e destacado** (art. 11, I), ou uma das outras exceções legais estritas, avaliada por advogado. `[V]` texto; `[E]` aplicação.
- **Compartilhamento de saúde com Google para vantagem econômica.** Art. 11, §4º:
  > “É vedada a comunicação ou o uso compartilhado entre controladores de dados pessoais sensíveis referentes à saúde com objetivo de obter vantagem econômica, exceto nas hipóteses relativas a prestação de serviços de saúde, de assistência farmacêutica e de assistência à saúde, desde que observado o § 5º deste artigo, incluídos os serviços auxiliares de diagnose e terapia, em benefício dos interesses dos titulares de dados, e para permitir: …”
  - Se o distribuidor cobra pelo tutor e envia o diagnóstico de TDAH do aluno para o Google (outro controlador) como parte do serviço, essa operação precisa ser examinada contra essa vedação. `[V]` texto; `[E]` aplicação — **ponto jurídico crítico**.
- **Crianças e adolescentes.** Art. 14, caput: “O tratamento de dados pessoais de crianças e de adolescentes deverá ser realizado em seu melhor interesse, nos termos deste artigo e da legislação pertinente.” Para crianças (art. 14, §1º), consentimento específico e em destaque de pelo menos um dos pais/responsável legal. `[V]`.
- **Transferência internacional.** Art. 33: só permitida nas hipóteses de adequação, garantias contratuais (cláusulas-padrão etc.), cooperação jurídica, proteção da vida, autorização da ANPD etc. Enviar dados para o Google nos EUA exige enquadramento (ex.: cláusulas contratuais específicas/patrão — Resolução CD/ANPD nº 19/2024). `[V]` texto; `[E]` aplicação.
- **Registro, RIPD, encarregado, segurança e incidente.**
  - Art. 37: controlador e operador devem manter registro das operações. `[V]`
  - Art. 38: a ANPD pode determinar RIPD, “inclusive de dados sensíveis”. A ANPD recomenda elaborar RIPD, por exemplo, quando o tratamento abranger “larga escala” (critério geral) e “dados pessoais sensíveis” (critério específico). — [ANPD — RIPD](https://www.gov.br/anpd/pt-br/canais_atendimento/agente-de-tratamento/relatorio-de-impacto-a-protecao-de-dados-pessoais-ripd), modificado em 23/09/2026 `[V]`.
  - Art. 41: “O controlador deverá indicar encarregado pelo tratamento de dados pessoais.” `[V]`
  - Art. 46: medidas de segurança técnicas e administrativas; §2º desde a concepção do produto/serviço. `[V]`
  - Art. 48: comunicar à ANPD e ao titular incidente que possa acarretar risco ou dano relevante. `[V]`

**Quem é “controlador” na prática?**
- Se o distribuidor **decide finalidades e meios** (coleta nome/e-mail/diagnóstico, monta prompt, envia ao Google, guarda histórico, personaliza), ele é **controlador** desse tratamento (art. 5º, VI) `[V]` texto; `[E]` enquadramento.
- O Google, nos produtos de consumo (Gemini Apps, Gemini Notebook, Antigravity consumidor), **não age como mero operador**: define finalidades próprias (melhorar serviços, treinar modelos, segurança) e tem política de privacidade própria. Isso torna o distribuidor e o Google **controladores independentes** ou exige análise de controladoria conjunta — não presumir que “o Google é o operador e está tudo coberto”. `[E]` (não há decisão da ANPD específica para esse caso).
- Se o distribuidor **apenas publica um `SKILL.md`/notebook** e não recebe, armazena nem intermedeia os dados do aluno (o aluno usa a própria conta direto no Google), o distribuidor pode **não tratar** dados de saúde; o risco cai muito. Ainda assim, se coleta e-mails para compartilhar a skill ou faz analytics, trata dados pessoais e precisa de base legal e aviso. `[E]`.
- Se for **uso pessoal, exclusivamente particular e não econômico**, o art. 4º, I afasta a LGPD para o indivíduo; **não** afasta para o distribuidor que oferece o serviço. `[V]` texto; `[E]` aplicação.

**Mitigações práticas para o distribuidor (recomendação):**
1. **Não coletar diagnóstico de TDAH.** O tutor pode ser adaptado a estilo de aprendizagem (passos curtos, revisão espaçada, check-ins, exemplos concretos) sem receber dado clínico. `[E]`.
2. Se o aluno quiser contar, oferecer campo opcional separado, com consentimento específico e destacado (art. 11, I), finalidade explícita, possibilidade de revogar, e **não** compartilhar com terceiros para vantagem econômica sem parecer jurídico. `[E]`.
3. Aviso de privacidade claro: qual dado vai para o Google, qual fica local, qual é armazenado, prazos, direitos (art. 18), contato do encarregado. `[E]`.
4. Minimização: prompts sem nome, sem escola, sem diagnóstico; instruir o aluno a desligar treinamento/revisão e usar chat temporário; para Notebook, não incluir relatórios médicos nas fontes se não forem necessários. `[E]`.
5. Segurança desde a concepção (art. 46, §2º), RIPD se alto risco (art. 38 + guia ANPD), plano de incidente (art. 48). `[E]`.
6. Se houver menores, avaliação específica do art. 14 e do ECA Digital; se público adulto, ainda assim bloquear coleta de dados de menores. `[E]`.

**Conclusão LGPD:** **sim, diagnóstico de TDAH atrai deveres reforçados** — dado sensível, base legal restrita, possível vedação de compartilhamento econômico, RIPD/segurança/encarregado e transferência internacional. A arquitetura mais segura é **não o distribuidor receber o diagnóstico** e deixar o dado o mais perto possível do aluno, com o mínimo de persistência. `[V]` para o texto legal; `[E]` para o enquadramento; **não é parecer jurídico**.

---

## 5. Tabela final — rota × atributos

| Rota | Cliques do leigo `[E]` | Permitida? | Cota de quem | Memória | Arquivos offline? | Mobile | Risco principal |
|---|---:|---|---|---|---|---|---|
| **(a) Gem compartilhado** | — | **Não** (removido 17/12/2026 p/ 18+ pessoais) `[V]` | Do usuário que conversava `[E]` | Não documentada; Memory é da conta | Não | Sim (antes) | Arquivos/instruções visíveis a quem tinha acesso; rota morta |
| **(a') Skills (sucessor)** | **~6** (e-mail) / ~10–12 (upload) | **Sim `[V]`** — 18+, conta pessoal; share só por e-mail/upload, sem link público | **Do aluno** (Free/Plus/Pro/Ultra) | Instruções persistem; Memory da conta é separada (18+, Keep Activity) | Não (nuvem); arquivos ficam na skill | **Sim** (app mobile; share só web) | Médio: treinamento/revisão conforme ajuste do Gemini Apps; 18+; sem Canvas/Deep Research/Guided Learning |
| **(b) Canvas app compartilhado** | 3–5 (web) | **Tecnicamente sim, mas não recomendada** `[V]` | Construir: criador; usar IA no app: **`[U]`** | Dados do app (Firestore) sim; memória pessoal não | Não | **Não** (link compartilhado não abre no app) | **Alto:** link público; dados multi-usuário visíveis/editáveis; criador vê; usuário não apaga |
| **(c) AI Studio Build por link** | 2–4 (se abrir) | **Não para consumidor/dados sensíveis `[V]`** (18+, “not for consumer use”, grátis proíbe dados sensíveis) | **Do criador** (chave de API/cota de API; plano AI Studio não cobre app externo) | Definida pelo app (Firestore etc.) | Não | Web (ou app Android nativo separado) | **Alto:** free tier treina/revisão humana; custo por token; 18+; código visível/forkável |
| **(d) Antigravity desktop + skill/plugin** | 15–25+ | **Sim `[V]`** — 18+ | **Do aluno** (Antigravity) | Histórico local de projetos/conversas | Local: sim (materiais); inferência: não | Não (desktop); Mobile é app separado | **Alto:** instalação/OAuth; 18+; inglês; consumidor treina por padrão; suporte |
| **(e) Antigravity CLI + casca local** | 25–40+ | **Sim `[V]`** — harness não modificado via ACP/`agy -p`; **não** pode tocar token nem virar proxy | **Do aluno** (Antigravity); se API key, da chave | Retomada de conversa/local; sem memória automática entre chats | Local: sim; inferência: não | Não (desktop); Remote Control via Antigravity Mobile | **Alto:** instalação/OAuth; 18+; treinamento consumidor; risco de suspensão se a casca violar Termos 6(a)-(c) |
| **(f) Gemini CLI** | — | **Não** para free/Plus/Pro/Ultra `[V]` (só enterprise/API paga) | Enterprise/chave paga | Legado | Local | Não (terminal) | Rota morta para o público; produto em sunset |
| **(g) Gemini API key** | Só desenvolvedor | **Grátis: Não `[V]`**; pago: possível, mas “not for consumer use” e 18+ | **Do dono da chave** (free tier ou paga) | Definida pelo app | Não | Via app | **Alto:** free treina/revisão e proíbe dados sensíveis; custo USD; 18+; cota grátis ≈20 req/dia `[E]` |
| **(h) Gemini Notebook compartilhado** | **4–5** | **Sim `[V]`** — link “qualquer pessoa com o link”/público, exige conta Google | **De cada colaborador** (própria cota; compartilhar não muda limites) | Dentro do notebook (fontes/chat/artefatos); não é memória pessoal | Não | **Sim** (app mobile) | **Médio:** link público expõe fontes; feedback pode ser revisado/retido 3 anos; visitante não adiciona fontes sem copiar |

**Legenda:** “offline” = funciona sem internet com arquivos locais. Nenhuma rota com inferência Google funciona offline; o Antigravity local guarda materiais no disco, mas a inferência é online. `[V]` para os fatos; cliques `[E]`.

---

## 6. Recomendação ranqueada

### 1º — Gemini Skills (sucessor dos Gems) — **pick verificado `[V]`**
- **Por que vence:** é a única rota que entrega **persona + instruções persistentes + arquivos de conhecimento** usando a **cota do próprio aluno** em free, AI Plus, Pro ou Ultra, com uso no **app mobile** e sem instalar nada. O aluno adiciona a skill uma vez (e-mail compartilhado ou upload de `SKILL.md`/zip) e depois chama `/nome` ou `@nome` em qualquer chat.
- **Versão/data:** recurso vivo do Gemini Apps; páginas oficiais acessadas em **2026-12-23**; não há número de versão público do app/skill. `[V]` — [Create & manage skills](https://support.google.com/gemini/answer/17094296?hl=en), [Transfer skills](https://support.google.com/gemini/answer/18977944?hl=en), [Transição Gems→skills](https://support.google.com/gemini/answer/18560919?hl=en).
- **Condição em que ganha:** aluno **18+**, conta Google pessoal, disposto a receber por e-mail/baixar um arquivo; conteúdo do tutor cabe em 100 MB; aceita que a skill **não** usa Canvas/Deep Research/Guided Learning; o tutor é instrucional (não depende dessas ferramentas).
- **Como distribuir:** (i) dono cria a skill no Gemini web → Customize → Skills → Create → Upload (ou Create manually) → adiciona `SKILL.md` + referências; (ii) compartilha com o e-mail do aluno como **Viewer** (não Editor, para o aluno não alterar); (iii) aluno abre o e-mail → Open → Add skill → usa `/` ou `@`. Alternativa sem e-mail: entregar um `.zip`/pasta com `SKILL.md` na raiz e instruções de upload (mais cliques).
- **Privacidade:** orientar o aluno a revisar Gemini History (treinamento) e usar chat temporário se quiser; não colocar diagnóstico de TDAH nos arquivos da skill. `[V]` para os controles; `[E]` para a recomendação.
- **Riscos:** compartilhamento por e-mail ainda não é link público; 18+; treinamento/revisão conforme ajuste; mudanças de produto (o próprio Google substituiu Gems em ~1 mês). Mitigação: manter o `SKILL.md` versionado e um notebook de backup.

### 2º — Gemini Notebook compartilhado (ex-NotebookLM) — **pick verificado `[V]`**
- **Por que fica em 2º:** é o **menor atrito real** (link + login Google), funciona no **mobile**, é **grátis**, 13+, disponível no Brasil, e cada aluno usa a **própria cota**; o conteúdo não é usado para treinar salvo feedback. É imbatível para um tutor **grounded em fontes** (apostilas, PDFs, vídeos) com study guides, quizzes, flashcards, audio overviews e mapas mentais.
- **Versão/data:** **Gemini Notebook**, renomeado em **16/07/2026**; páginas oficiais acessadas em **2026-12-23** `[V]` — [Google Blog](https://blog.google/innovation-and-ai/products/gemini-notebook/notebooklm-gemini-notebook), [Learn about Gemini Notebook](https://support.google.com/gemininotebook/answer/16164461?hl=en).
- **Condição em que ganha:** o tutor é um **curso/companheiro de estudo baseado em materiais** (não uma persona que lembra do aluno); o aluno é 13+; aceita link “qualquer pessoa com o link” (ou público) e conta Google; não precisa adicionar fontes próprias.
- **Como distribuir:** dono cria o notebook, sobe as fontes, adiciona instruções no chat/notas, gera artefatos, clica Share → “Anyone with a link” → Copy link → envia ao aluno. Aluno abre → login Google → pergunta.
- **Riscos:** link público expõe fontes e artefatos; feedback (polegar) pode ser revisado e retido por 3 anos; não é memória pessoal; o aluno não adiciona fontes sem copiar (quando permitido).

### Frontier / stretch — Antigravity CLI + casca desktop via ACP/headless — **permitido `[V]`, condicional `[E]`**
- **Versão/data:** Antigravity App **2.43.0** (links de instalador na doc oficial), SDK `google-antigravity` **0.1.24 Alpha**, CLI `agy` sem número fixo na página de referência; páginas acessadas em **2026-12-23** `[V]` — [Get started](https://antigravity.google/docs/getting-started), [SDK overview](https://antigravity.google/docs/sdk/overview), [ACP](https://antigravity.google/docs/cli/acp).
- **O que compra:** experiência 100% própria, com marca e UX do distribuidor, usando a **cota Antigravity do aluno** (free/Plus/Pro/Ultra), sem depender do app Gemini; o harness oficial continua cuidando de login, ferramentas e cota. É explicitamente permitido (“wrapping it with a third-party UI (for example, via Agent Client Protocol)”; `agy -p` headless), e o Google cita o T3 Code como exemplo de app que roda o runtime oficial via ACP.
- **Delta/limite:** 18+, instalar CLI + OAuth, prompts em inglês, cota compartilhada e não publicada, dados de consumidor usados para treinamento por padrão (opt-out em Settings), e a casca precisa ser mantida. **Não pode** ler o token OAuth, chamar a API do Gemini por fora, modificar o runtime ou usar `agy` como proxy de modelo. SDK Python `google-antigravity` **não** usa plano Google AI (só API key/ADC/local) — não serve para esta rota.
- **Quando faria sentido:** se o distribuidor quiser produto próprio e aceitar o suporte; para o leigo, só com instalador empacotado, login guiado e teste de usabilidade. Não é a escolha para “abrir e usar” hoje.

### Atalho de custo zero (não é uma das 8 rotas) — Guided Learning nativo
- `[V]` O Gemini já tem **Guided Learning** embutido (Add Files → More tools → Guided Learning), disponível para quem está logado, sem criar skill/notebook; pode receber arquivos/imagem. — [Use learning tools in Gemini Apps](https://support.google.com/gemini/answer/16448384?hl=en). Não é personalizável/compartilhável como tutor próprio, e **não funciona junto com Skills**; serve como baseline para o aluno que não quer instalar nada.

### Lista de descarte (com motivo)
- **Gem compartilhado:** removido em 17/12/2026 para contas pessoais 18+ `[V]`.
- **Canvas app:** link público + dados multi-usuário + criador vê + sem delete + não abre no app mobile `[V]`; cota do visitante `[U]`.
- **AI Studio Build:** 18+, “not for consumer use”, free tier treina e proíbe dados sensíveis, custo/cota na chave do criador `[V]`.
- **Antigravity desktop:** permitido, mas instalação/OAuth/18+/inglês/treinamento consumidor; atrito alto `[V]`.
- **Gemini CLI:** só enterprise/API paga desde 18/06/2026 `[V]`.
- **API key free:** proibida para dados sensíveis/pessoais e “not for consumer use” `[V]`; **API paga:** custo por token e mesmo limite de finalidade `[V]`.
- **SDK `google-antigravity` com plano do aluno:** autenticação só por API key/ADC/modelos locais `[V]`.
- **Piloto Ultra em apps de terceiros:** só 7 apps listados, só Ultra, até 09/01/2027, termos de Unpaid Services (treinamento) — não é casca própria `[V]`.

---

## 7. Desconhecidos, conflitos e o que não foi verificado

| # | Unknown / conflito | Status | Impacto na decisão |
|---|---|---|---|
| 1 | Limites numéricos atuais do **free tier da Gemini API** para modelos de texto | `[U]` oficialmente não publicados; `[E]` fórum: 5 RPM/20 RPD/250K TPM para Hydrogen (14/12/2026) | Não muda o veredito (free tier já falha por termos/privacidade) |
| 2 | Cota de quem usa **recursos Gemini-powered de um Canvas app compartilhado** | `[U]` — docs não dizem; não testado (exigiria login) | Reforça não recomendar Canvas; não é decisivo |
| 3 | Link de **AI Studio Build** exige login do visitante? | `[U]` — docs não dizem; app pode ter Firebase Auth | Não muda o veredito (termos de consumidor/dados) |
| 4 | **Compartilhamento de Skills por link público** | Hoje `[V]` só por e-mail; Google diz que “em breve” skills terão recursos de Gems, incluindo compartilhar e adicionar arquivos do Drive/Notebooks — sem data | Se chegar, Skills fica ainda melhor; hoje o fluxo é e-mail/upload |
| 5 | Limite de **caracteres** das instruções de Gem/Skill | `[U]` — Google não publica; “~4.000” é estimativa de terceiros | Não usar como número oficial; validar no editor |
| 6 | **Memory** com Skills (se a skill pode ou não controlar memória entre chats) | `[U]` — Memory é recurso separado da conta; não há doc de interação | Assumir que memória não é garantida; o `SKILL.md` precisa conter o essencial |
| 7 | Números exatos de cota do **Antigravity** por plano | `[U]` — docs dizem que variam com capacidade e não publicam tabela | Não usar Antigravity como rota principal de leigo |
| 8 | **Conflito de publicação do AI Studio Build:** Build docs dizem Starter Tier publica 10 apps sem billing; Google One restrictions dizem que publicar exige Cloud Run + GCP + chave paga | `[V]` conflito entre páginas oficiais (acesso 2026-12-23) | Não afeta o veredito (termos/dados); confirmar antes de publicar |
| 9 | **LGPD:** qualificação do Google como controlador/operador nos produtos de consumo; se o envio de TDAH do distribuidor ao Google cai na vedação do art. 11, §4º; existência de adequação para transferência internacional | `[E]`/`[U]` — texto legal `[V]`, enquadramento depende de fatos e parecer | **Risco jurídico crítico**; validar com advogado antes de coletar diagnóstico |
| 10 | **Antigravity em inglês** — Google One restrictions diz “Available in English for prompts and instructions”; docs têm versão pt-BR, mas não há garantia de UI/experiência em português | `[V]` para a restrição; experiência real `[U]` | Reforça não recomendar para leigo brasileiro |
| 11 | **Menores de 18:** Skills/Canvas IA/AI Studio/Antigravity são 18+; Gemini Notebook e Gemini base aceitam 13+ | `[V]` | Se o público incluir adolescentes, só Notebook/Gemini base; não usar Skills |

---

## 8. Coverage receipt (6 entradas)

1. **Primer:** disparou por ignorância objetiva sobre o estado 2026-12 (Gems removidos, Skills, Antigravity 2/CLI/SDK/ACP, Gemini CLI enterprise, NotebookLM→Gemini Notebook, Gemini 4/planos BRL). Fontes de orientação: [Gemini Apps limits](https://support.google.com/gemini/answer/16275805?hl=en), [Transição Gems→skills](https://support.google.com/gemini/answer/18560919?hl=en), [Antigravity FAQ](https://antigravity.google/docs/faq), [Get started](https://antigravity.google/docs/getting-started), [NotebookLM→Gemini Notebook](https://blog.google/innovation-and-ai/products/gemini-notebook/notebooklm-gemini-notebook), [planos BR](https://gemini.google/br/subscriptions/?hl=pt-BR). Atributos extraídos: atrito (cliques), permissão (termos), cota (de quem), persistência (instruções/arquivos/memória), canal (web/mobile/offline), privacidade/risco. Não resolvido no primer: quais rotas ainda existem e com quais termos — resolvido nas seções 3–5.
2. **Canais e candidatos:** (i) autoridade oficial Google (Help Center, docs AI Studio/Antigravity/Gemini API, blog Google, repositório oficial) — nominou 12+ recursos/rotas: Gems, Skills, Canvas, AI Studio Build, Antigravity App/CLI/Web/Mobile, SDK, ACP, Gemini CLI, Gemini API, Gemini Notebook, Guided Learning, Memory, piloto Ultra em apps de terceiros; (ii) legislação brasileira oficial (Planalto, ANPD) — nominou deveres LGPD; (iii) fórum oficial de desenvolvedores Google — nominou apenas limites numéricos do free tier (`[E]`) e limite de ~4.000 caracteres de Gem (`[U]`), usados como pista, não para decidir. Total de canais independentes: 3 tipos.
3. **Instrumentos encontrados → uso:** (a) **matriz de recursos por plano** [16275805](https://support.google.com/gemini/answer/16275805?hl=en) — usada como índice/harness de fit (Free/Plus/Pro/Ultra × Canvas/Skills/Deep Research/Tasks etc.); limites: não cobre Antigravity/API/Notebook; (b) **página de preços/planos BR** — usada como índice de custo (BRL); (c) **Help Center search** — usado como índice de rotas; (d) **dashboard de rate limits do AI Studio** — instrumento oficial, mas exige login; não acessado (restrição do brief), então limites numéricos ficaram `[U]`; (e) **calculadora de custo da API** não foi usada; preços unitários USD da página oficial; (f) **checklist LGPD** construído a partir da lei + guia RIPD da ANPD (não é instrumento oficial de avaliação de caso concreto).
4. **Consultas property-first por índice/canal (re-executáveis):**
   - **Índice A — Help Center Gemini (site search):** `site:support.google.com/gemini Gems create instructions character limit knowledge files 10 files 100 MB memory`; ordenação relevância; N=5 retornados, total não exibido; rota: busca site; nomeados: “About the transition from Gems to skills”, “Create & manage skills for Gemini Apps”, “Transfer skills from other platforms”, “Attach & analyze files in Gemini Apps”, “Tips for creating custom Gems”. Resultado: Gems removidos; Skills 18+, 100 MB.
   - **Índice A2 — Help Center Gemini (Canvas):** `site:support.google.com/gemini Canvas share Gemini app quota who can use`; relevância; N=5; nomeados: “Canvas safety & security”, “Create docs, apps & more with Canvas”, “Gemini Apps Privacy Hub”, release notes. Resultado: link público, 18+ para IA, sem mobile.
   - **Índice B — Help Center Gemini Notebook:** `site:support.google.com/notebooklm share notebook public link anyone view sign in limits 2026`; relevância; N=5; nomeados: “Use public notebooks…”, “Create a notebook…”, “Upgrade Gemini Notebook…”. Resultado: “Anyone with a link” exige conta Google; compartilhar não muda limites.
   - **Índice C — matriz de planos (filtro por atributo):** [16275805](https://support.google.com/gemini/answer/16275805?hl=en), filtro = planos Free/Plus/Pro/Ultra, atributo = recurso disponível; N=4 colunas × 18 linhas; nomeados: Canvas, Skills, Deep Research, Quizzes, Audio overviews, Tasks etc. Resultado: Canvas/Skills em todos os planos; Deep Research em todos; tarefas pagas em Plus+.
   - **Índice D — Gemini API:** [Available regions](https://ai.google.dev/gemini-api/docs/available-regions) filtro país=Brasil → presente; [pricing](https://ai.google.dev/gemini-api/docs/pricing) filtro Free Tier → Hydrogen/Helium/3.8 Flash grátis com “Used to improve our products: Yes”; Carbon/Neon indisponíveis; [rate-limits](https://ai.google.dev/gemini-api/docs/rate-limits) → limites numéricos não publicados, dashboard autenticado. **Landed cost:** não há compra física/importação; custo BRL dos planos vem da página Google BR (acesso 2026-12-23); custo de API é USD por 1M tokens (página oficial, acesso 2026-12-23), sem conversão para BRL na fonte oficial.
5. **Hops de relação e catálogo:** Gems → **Skills** (promovido; substitui Gems), Gems → **Guided Learning** (não compatível com Skills; mantido como baseline), Gems → **Notebooks** (fonte de Skill; não compartilhável junto), Skills → **Notebooks no Gemini** (não confundir com Gemini Notebook standalone); Antigravity CLI → **ACP** (promovido; permite casca), **SDK** (rejeitado para plano Google AI; só API key/ADC/local), **T3 Code** (exemplo oficial de wrapper ACP), **Antigravity Mobile** (promovido como frontier mobile; não resolve leigo), **Antigravity Web** (remote agents); AI Studio Build → **Antigravity Agent** (motor), **Starter Tier** (publicação), **Google AI plans** (não cobrem app externo), **Ultra em apps de terceiros** (7 apps, piloto até 09/01/2027); NotebookLM → **Gemini Notebook** (renomeado 16/07/2026); Planos Google AI → **Antigravity, AI Studio, Gemini Notebook** (benefícios).
6. **Excluídos só por falta de verificação vs. falharam critérios:**  
   - **Falharam critérios `[V]`:** Gem compartilhado (removido); Canvas (privacidade/mobile); AI Studio Build (18+, consumer use, dados sensíveis); Antigravity desktop (atrito/18+/privacidade); Gemini CLI (sem free/AI plans); API key free (termos/dados); API paga (custo/finalidade); SDK com plano (sem auth de plano); piloto Ultra (7 apps, prazo, Unpaid).  
   - **Só não verificados `[U]` (não usados como base de pick):** cota do visitante em Canvas; login do visitante em Build; compartilhamento por link de Skills; limite de caracteres de Gem/Skill; interação Memory×Skill; números exatos de cota Antigravity; enquadramento LGPD do caso concreto.  
   - **Saturação:** a última rodada de busca não trouxe rota qualificada nova; o veredito é “melhor encontrado com a evidência oficial disponível”, não uma verdade eterna — o próprio Google muda produtos (Gems→Skills em semanas).

---

## 9. Fontes primárias (URL, data, uso)

| Fonte | Data / acesso | Uso |
|---|---|---|
| [About the transition from Gems to skills](https://support.google.com/gemini/answer/18560919?hl=en) | Sem data visível; acesso 2026-12-23 | Remoção de Gems, prazos, Skills, limitações |
| [Create & manage skills for Gemini Apps](https://support.google.com/gemini/answer/17094296?hl=en) | Sem data visível; acesso 2026-12-23 | 18+, mobile, share por e-mail, 100 MB, sem Canvas/Deep Research/Guided Learning |
| [Transfer skills from other platforms](https://support.google.com/gemini/answer/18977944?hl=en) | Sem data visível; acesso 2026-12-23 | Requisitos de `SKILL.md`, 10 MB/100 arquivos |
| [Use Gems in Gemini Apps](https://support.google.com/gemini/answer/15146780?hl=en) / [Share a Gem](https://support.google.com/gemini/answer/16504957?hl=en) | Páginas legadas; acesso 2026-12-23 | Fatos históricos de Gems; limites/arquivos |
| [Gemini Apps Privacy Hub](https://support.google.com/gemini/answer/13594961?hl=en) | Last updated 14/12/2026 | Treinamento, revisão humana, retenção, Canvas |
| [Gemini Apps limits & feature availability](https://support.google.com/gemini/answer/16275805?hl=en) | Sem data visível; acesso 2026-12-23 | Matriz de planos, países, context window, 13+ |
| [Google AI plans in Google AI Studio](https://aistudio.google.com/docs/google-ai-plans.md?hl=en) | Acesso 2026-12-23 | Cota AI Studio só na web; créditos; limites |
| [Build apps in Google AI Studio](https://aistudio.google.com/docs/aistudio-build-mode.md) | Acesso 2026-12-23 | Share, cota do criador, API key, Starter Tier |
| [Gemini API Additional Terms](https://ai.google.dev/gemini-api/terms) | Effective 23/03/2026 | 18+, não-consumidor, dados no grátis, paid |
| [Gemini API pricing](https://ai.google.dev/gemini-api/docs/pricing) / [rate limits](https://ai.google.dev/gemini-api/docs/rate-limits) | Acesso 2026-12-23 | Free tier, preços USD, limites não publicados |
| [Create docs, apps & more with Canvas](https://support.google.com/gemini/answer/16047321?hl=en) / [Canvas safety](https://support.google.com/gemini/answer/16419134?hl=en) | Acesso 2026-12-23 | Canvas, 18+, link público, mobile, dados |
| [Antigravity FAQ](https://antigravity.google/docs/faq) / [Termos Adicionais](https://antigravity.google/terms) | Sem data visível; acesso 2026-12-23 | Permissão de ACP/headless, proibições, dados |
| [Antigravity Get started](https://antigravity.google/docs/getting-started) / [Authenticate](https://antigravity.google/docs/install) | Acesso 2026-12-23 | Instalação Windows, login, CLI, API key |
| [Antigravity CLI Headless](https://antigravity.google/docs/cli/headless) / [ACP](https://antigravity.google/docs/cli/acp) / [SDK](https://antigravity.google/docs/sdk/overview) | Acesso 2026-12-23 | Interfaces não interativas, ACP, SDK v0.1.24 Alpha |
| [Antigravity Plans](https://antigravity.google/docs/plans) / [Skills](https://antigravity.google/docs/skills) / [Plugins](https://antigravity.google/docs/plugins) / [Mobile](https://antigravity.google/docs/mobile/overview) | Acesso 2026-12-23 | Cota, skills, plugins, mobile |
| [Google AI Ultra em apps de terceiros](https://aistudio.google.com/docs/google-ai-plan-in-other-apps.md) | Acesso 2026-12-23; piloto até 09/01/2027 | 7 apps, só Ultra, termos Unpaid, T3 Code/ACP |
| [Gemini CLI README](https://github.com/google-gemini/gemini-cli) / [anúncio 19/05/2026](https://github.com/google-gemini/gemini-cli/discussions/27274) / [deprecations](https://developers.google.com/gemini-code-assist/docs/deprecations) | 19/05/2026; acesso 2026-12-23 | Fim do free/AI plans em 18/06/2026; enterprise |
| [NotebookLM is now Gemini Notebook](https://blog.google/innovation-and-ai/products/gemini-notebook/notebooklm-gemini-notebook) | 16/07/2026 | Renomeação |
| [Learn about Gemini Notebook](https://support.google.com/gemininotebook/answer/16164461?hl=en) / [public notebooks](https://support.google.com/gemininotebook/answer/16322204?hl=en) / [usage limits](https://support.google.com/gemininotebook/answer/17670842?hl=en) / [plans](https://support.google.com/gemininotebook/answer/16213268?hl=en) / [privacy](https://support.google.com/gemininotebook/answer/17004255?hl=en) | Acesso 2026-12-23 | Compartilhamento, cota, limites, idade, dados |
| [Google One benefit restrictions](https://support.google.com/googleone/answer/16105039?hl=en) | Acesso 2026-12-23 | Idades (AI Studio/Antigravity/Notebook), inglês |
| [Planos Google AI Brasil](https://gemini.google/br/subscriptions/?hl=pt-BR) | Acesso 2026-12-23 | Preços BRL, recursos |
| [LGPD — Lei 13.709/2018](https://www.planalto.gov.br/ccivil_03/_ato2015-2018/2018/lei/l13709.htm) | Texto compilado; acesso 2026-12-23 | Arts. 5º, 11, 14, 33, 37–41, 46, 48 |
| [ANPD — RIPD](https://www.gov.br/anpd/pt-br/canais_atendimento/agente-de-tratamento/relatorio-de-impacto-a-protecao-de-dados-pessoais-ripd) | Modificado 23/09/2026 | Alto risco, dados sensíveis, RIPD |
| [Google Account age requirements](https://support.google.com/accounts/answer/1350409?hl=en) | Acesso 2026-12-23 | Brasil 13+ |
| [Use learning tools in Gemini Apps](https://support.google.com/gemini/answer/16448384?hl=en) | Acesso 2026-12-23 | Guided Learning |
| [Use your Google AI Ultra plan in eligible coding agents](https://aistudio.google.com/docs/google-ai-plan-in-other-apps.md) | Acesso 2026-12-23 | Piloto Ultra, ACP/T3 Code |

## 10. Achados laterais (para `achados.md`/memória do lead — não persistidos aqui por restrição de escrita)

- `resource | Gems→Skills transition (Google Help 18560919) | https://support.google.com/gemini/answer/18560919 | acesso 2026-12-23 | Gems removidos para 18+ pessoais em 17/12/2026; Skills é o sucessor com share por e-mail, 100 MB, 18+ | usar em qualquer plano de tutor no Gemini | verificado`.
- `resource | Antigravity ACP/headless permission (FAQ + Terms item 6) | https://antigravity.google/docs/faq | acesso 2026-12-23 | Google permite explicitamente wrapper de terceiros via ACP/headless, proíbe token/proxy/revenda | arquitetura de casca local | verificado`.
- `resource | Gemini CLI end for consumer/AI plans | https://github.com/google-gemini/gemini-cli/discussions/27274 | 19/05/2026 (efeito 18/06/2026) | free/Pro/Ultra migraram para Antigravity CLI | não recomendar Gemini CLI | verificado`.
- `resource | NotebookLM → Gemini Notebook | https://blog.google/innovation-and-ai/products/gemini-notebook/notebooklm-gemini-notebook | 16/07/2026 | nome e domínio novos; mesma ferramenta | compartilhamento de tutor grounded | verificado`.
- `resource | ANPD RIPD guidance | https://www.gov.br/anpd/pt-br/canais_atendimento/agente-de-tratamento/relatorio-de-impacto-a-protecao-de-dados-pessoais-ripd | modificado 23/09/2026 | dados sensíveis + larga escala = alto risco; RIPD recomendado | LGPD do tutor | verificado`.

---

**Fim do relatório.** Status: completo; nenhuma conta acessada, nada instalado, nenhum subagente iniciado; única escrita: este arquivo.
