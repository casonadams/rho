# Changelog

## [0.19.0](https://github.com/casonadams/rho/compare/v0.18.1...v0.19.0) (2026-12-26)


### ⚠ BREAKING CHANGES

* **provider:** remove Google Antigravity

### Features

* **cli:** support Agent Client Protocol over stdio ([7dfe369](https://github.com/casonadams/rho/commit/7dfe36957d20ddbb30e53efd84711f2a528dd4fc))
* **config:** support per-provider context windows ([e5ecb42](https://github.com/casonadams/rho/commit/e5ecb42642ff7e9f57fee84440a7d2ca71433148))
* **provider:** remove Google Antigravity ([041ae62](https://github.com/casonadams/rho/commit/041ae6213e68682ce6c5381c1d7381b56f1772fe))


### Bug Fixes

* **edit:** treat empty region anchors as omitted ([7901060](https://github.com/casonadams/rho/commit/7901060c7ca49ee795adcb9f26e4286a561a7a27))
* **local:** detect llama.cpp context windows ([514c330](https://github.com/casonadams/rho/commit/514c330777e6004f92466dd59ee7be41dc195ded))
* **read:** treat blank symbols as omitted ([3334691](https://github.com/casonadams/rho/commit/3334691aff704b3065ad2388fedb7a7da39b7fdd))
* **www:** remove vulnerable RSA dependency ([390efde](https://github.com/casonadams/rho/commit/390efde8c2f86fbaecdf5c3ea3adf3485e5a52f0))

## [0.18.1](https://github.com/casonadams/rho/compare/v0.18.0...v0.18.1) (2026-12-05)


### Bug Fixes

* **antigravity:** update hub header, model routing, and rustls crypto provider ([d6ef4e7](https://github.com/casonadams/rho/commit/d6ef4e79c7bdc3e7efd82e3b63377697db0b69a3))

## [0.18.0](https://github.com/casonadams/rho/compare/v0.17.0...v0.18.0) (2026-11-28)


### ⚠ BREAKING CHANGES

* **hooks:** turn_end hook scripts that matched "Completed" must match "completed".

### Features

* add /wt session worktrees, CoW cloning, and worktree(create) ([6d00037](https://github.com/casonadams/rho/commit/6d000371b3116d10570969a5a6972f1b11b99481))
* add /wt session worktrees, CoW cloning, and worktree(create) ([d418280](https://github.com/casonadams/rho/commit/d418280f8677804e4cf36b10e870210d210461e9))
* add auto session title summarization and terminal titlebar ([ceca570](https://github.com/casonadams/rho/commit/ceca570357ac77558f23aa238ccbefe6ae60f3e5))
* add auto session title summarization and terminal titlebar ([40a7d82](https://github.com/casonadams/rho/commit/40a7d8200b012ece6d2395d4397ab3fad39d1ef3))
* add configurable prompt, segmented status bar, and per-turn telemetry ([08ae81d](https://github.com/casonadams/rho/commit/08ae81db136dea98e6eade9a71cda577005d7a1a))
* add configurable prompt, segmented status bar, and per-turn telemetry ([faac102](https://github.com/casonadams/rho/commit/faac102fc89269d92e71a5efda88c3556a253f49))
* add ephemeral turns, session recap, /btw, /fork mux, and auto thinking ([8e61784](https://github.com/casonadams/rho/commit/8e617846947629c97249d2946f33c988dc52466a))
* **audit:** explain empty scopes and return a one-line summary ([3101021](https://github.com/casonadams/rho/commit/3101021e50ebe63083327ca598d219f7a3288558))
* **chatgpt:** honour the thinking level and keep cache affinity per conversation ([396ef96](https://github.com/casonadams/rho/commit/396ef96e930d6f7d7f89c4a1564648fd94e2bb09))
* **config:** read global MCP servers from RHO_HOME when it is set ([41ff4b2](https://github.com/casonadams/rho/commit/41ff4b291cc76cd4590584ad39378e0a2f07345f))
* **engine:** compact before the context overflows, for every agent ([aa40ab0](https://github.com/casonadams/rho/commit/aa40ab06811171837744c0f506253732e488ca6d))
* gate new features behind opt-in settings, show full bash commands, add roadmap ([8ce6012](https://github.com/casonadams/rho/commit/8ce6012b5b7e43717d8ea57b0cde25c73551f3d8))
* **hooks:** send turn_end for every turn end, with the error for failed turns ([7fd0935](https://github.com/casonadams/rho/commit/7fd0935e38adc15db1399db8c731dcd20556451a))
* **modal:** jump to approval options with 1-9 and show it in the hint ([ddb396e](https://github.com/casonadams/rho/commit/ddb396e6ca03c8b8a8475602a29f14ac53b59857))
* native Gemini 4, DecisionModel guard (.guard.yml + audit log), direnv, and syntax highlighting ([a9beb70](https://github.com/casonadams/rho/commit/a9beb7043df73835c062795e5d65870318aeba5c))
* native Gemini 4, DecisionModel guard, direnv, and highlighting ([594c321](https://github.com/casonadams/rho/commit/594c3210ed1e58a39a10b2e53dccabc325a59a86))
* **repl:** enable live autocomplete popup and Esc priority mid-turn ([888bd28](https://github.com/casonadams/rho/commit/888bd28e06f4f8996b3fe6c5f65ceed6fa78c9d2))
* **repl:** enable live autocomplete popup and Esc priority mid-turn ([e4f06de](https://github.com/casonadams/rho/commit/e4f06de5aa4ab011e71550c153193ae257111f08))
* **repl:** unify slash command registry, /help &lt;cmd&gt;, and mid-turn execution ([e3bb57d](https://github.com/casonadams/rho/commit/e3bb57df97cb30f2580b18e4a02d032f9f3dd5a9))
* **repl:** unify slash command registry, /help &lt;cmd&gt;, and mid-turn execution ([e228760](https://github.com/casonadams/rho/commit/e2287609268a72989d3ae02d162b684ec2e1c25f))
* **search:** add exa provider and immediate mid-turn worktree relocation ([d749b83](https://github.com/casonadams/rho/commit/d749b83d97bb2c72c86d65d38db7419362b2fd46))
* **search:** add exa provider and immediate mid-turn worktree relocation ([afd4b33](https://github.com/casonadams/rho/commit/afd4b33c34784673313e8149c59422424c0df7cb))
* **session:** restore session workspace directory on resume ([d40f5ee](https://github.com/casonadams/rho/commit/d40f5eedb5a0addb0e67726258b10e108ffa72ee))
* **session:** upgrade old sessions on resume, and keep rewound turns as a branch ([3d258fb](https://github.com/casonadams/rho/commit/3d258fb6063611b32cac4291ab904dde0e078962))
* **session:** write each turn's messages once (session format v3) ([e1edcd8](https://github.com/casonadams/rho/commit/e1edcd86c7b7a5cc80a7a72e2eeb0e140d5b868e))
* **subagent:** answer ask_parent questions while the subagent waits ([9ae2bc5](https://github.com/casonadams/rho/commit/9ae2bc5cabf53ed03323c6b1c70e99009e7dbabf))
* surface build/runtime metadata and unify editor line wrapping ([1765c6f](https://github.com/casonadams/rho/commit/1765c6f5890278c65463496c57bae06456d72395))
* **ui:** add configurable prompt divider_label ([afc8956](https://github.com/casonadams/rho/commit/afc895669f2293d5d0f4bd5ac86c1865fbe2f215))
* **ui:** add extensible model roles, A2UI v1.0 widgets, and ask tool ([b817240](https://github.com/casonadams/rho/commit/b817240651105237a7d700671bdf8d48eea6ff7e))
* **ui:** add extensible model roles, A2UI v1.0 widgets, ask tool, and structured tool cards ([ae77911](https://github.com/casonadams/rho/commit/ae77911949870638fbc11918190b543ad46c7e6e))
* **ui:** add structured tool cards, divider block style, delta diffs, and ansi fence rendering ([079be5e](https://github.com/casonadams/rho/commit/079be5e884d8124e4981755f4483444c65c37a9e))
* **ui:** pace streamed reply text and thinking like tool output ([d601eb7](https://github.com/casonadams/rho/commit/d601eb732444b05610aa5d0b7b1cbf97101bbc3c))
* **ui:** spread bursts of tool output over the pause that follows ([cd2ff89](https://github.com/casonadams/rho/commit/cd2ff895f3d19ec0cfa19f0697e0178c22e7c42f))
* **ui:** stream write content into a single fixed-size live card ([102e36a](https://github.com/casonadams/rho/commit/102e36ad90e26b9ba9c9088e9b496c644e46e891))
* **workflow:** add resume, default filter, run.id, and structured complete_task data ([c57a694](https://github.com/casonadams/rho/commit/c57a694de3f7c2f6fbf28c19e6622561be7e20dd))
* **workflow:** add write step, template filters, and templated agent use/model ([5838b8c](https://github.com/casonadams/rho/commit/5838b8c20c6cefc00cc4ad3130e7d97599ae9e8d))
* **workflow:** print a workflow's summary output after the run ([2a25555](https://github.com/casonadams/rho/commit/2a255553283f3734a0d4963f2147656ce89a5e4b))
* **workflow:** resume runs, pipelined audit hunts, and panel verification ([11873bf](https://github.com/casonadams/rho/commit/11873bf2b7a1dadf9c0b48bdcd17f749631de036))
* **workflow:** ship audit as a built-in workflow with scope and quoted args ([1edc9d9](https://github.com/casonadams/rho/commit/1edc9d913006ebe6a694e27cd1c67b530475cb3d))
* **www:** add configuration reference page and fix mobile navigation ([0f03621](https://github.com/casonadams/rho/commit/0f036218a505482c8a7995ff393cc9ab2e996dd5))
* **www:** rebuild the website as an nsh app in Rust ([f4ab468](https://github.com/casonadams/rho/commit/f4ab468e174245c3b00bdd18355bcf223262a759))


### Bug Fixes

* address PR [#76](https://github.com/casonadams/rho/issues/76) review findings for status bar, layout, and telemetry ([eed23f7](https://github.com/casonadams/rho/commit/eed23f73a2fd9ed427c04d7a8e57481dbba55bee))
* **ask:** key questions internally so any id the model picks works ([4783271](https://github.com/casonadams/rho/commit/478327188957c12fcdcacf278069c740571bb24e))
* **audit:** keep dedupe output small enough to fit one answer ([5c95df8](https://github.com/casonadams/rho/commit/5c95df8cdf5e7ec3e8fa2accbb7f8f5c1b3484d3))
* **auth:** resolve env secret commands without blocking the runtime ([25ed4a6](https://github.com/casonadams/rho/commit/25ed4a6a470eb6a20c52180481127c0fbd0f13aa))
* **auth:** strip control characters from OAuth callback text ([7e173f0](https://github.com/casonadams/rho/commit/7e173f0bbae7d210b29510d169379130ab4f6718))
* **bash:** never move a command to the background when no agent owns it ([ee8df46](https://github.com/casonadams/rho/commit/ee8df46aaa9763291748e145e6d4abe65816933f))
* **chatgpt:** error when the stream closes without a terminal event ([02680b7](https://github.com/casonadams/rho/commit/02680b7600f9d895f4393019193115dcaf454a8b))
* **chatgpt:** send images and surface token refresh failures ([e53c376](https://github.com/casonadams/rho/commit/e53c376c000ecf7050a6fd720ed26945494c68d5))
* **chatgpt:** send stateless requests and replay encrypted reasoning ([75c3193](https://github.com/casonadams/rho/commit/75c31932f3d973ad1b3eac6a9cbf135182d097ed))
* **ci:** serialize release workflow and fix flaky LSP rename test ([e26e65f](https://github.com/casonadams/rho/commit/e26e65f1478a556eb794ba6e989501dfa0179203))
* **claude:** error when the stream closes before message_stop ([47f92c0](https://github.com/casonadams/rho/commit/47f92c04557ce685c437e82b77a8248cccaf540f))
* **claude:** map claude-sonnet-4-5 to its real snapshot id 20250929 ([e769a9f](https://github.com/casonadams/rho/commit/e769a9f5fd84ab51e349fdb4d2679e71e1491788))
* clean partial files on FICLONE fallback in WorktreeStore::create ([5e20946](https://github.com/casonadams/rho/commit/5e209469e20b698f236069e3ab020f4dd0d7e9ae))
* **cli:** reject unknown --mode values and report failures with a non-zero exit ([98d7626](https://github.com/casonadams/rho/commit/98d76266ab055e3af5199e96fc79d6d8c0dacf4e))
* **compaction:** strip only an explicit ordinal marker when re-parsing a prior summary ([95858bc](https://github.com/casonadams/rho/commit/95858bc6f09f9bbcefe5a64e2a50ea858c108646))
* **compactor:** report demotion and summary failures, and drop the unused structured summary ([0e74ba3](https://github.com/casonadams/rho/commit/0e74ba3a7db76e874c7fe4fdb8077a4311af3a06))
* **config:** change only the saved key in config.toml, and type web_fetch modes ([058623f](https://github.com/casonadams/rho/commit/058623f418dc53e33058a23b28765ccc3a4af55f))
* **config:** keep unknown keys on save, restore v0.10 model/provider, warn on unsupported [models] keys ([e3252ee](https://github.com/casonadams/rho/commit/e3252eefbe8158d78f0f73efe948697b7bfadb76))
* **edit:** pick the file's majority line ending instead of CRLF on any CRLF ([8a8f68d](https://github.com/casonadams/rho/commit/8a8f68d47406b623f08bcff0bbdc08ea45c28092))
* **engine:** build engines from built-in tools with the runtime those tools use ([406b8e2](https://github.com/casonadams/rho/commit/406b8e2b09523f0dc8f99250622344b6e3fd9a23))
* **engine:** compact with the model the session switched to ([63d4a0e](https://github.com/casonadams/rho/commit/63d4a0eb977fd54b86f3e1b27ec4845ca2e5a17e))
* **engine:** keep the turn in step with the session after compaction ([ca97315](https://github.com/casonadams/rho/commit/ca9731553fe1ef959983bf4b3464198ff65191ef))
* **engine:** plan each tool call under its own card, and test view parity through the sink ([e6cf9f1](https://github.com/casonadams/rho/commit/e6cf9f1156944784b5b1fb534c7d45c3b3ad0f13))
* **engine:** record a content-filter error as a filtered turn ([c582764](https://github.com/casonadams/rho/commit/c582764c3ce7ef3f48ad255d02b2e81f1124c02f))
* **engine:** register the cancellation waiter before reading the flag ([f68f506](https://github.com/casonadams/rho/commit/f68f506024835f7d3945810763e9b6b0f767329e))
* **engine:** report role-decision failures and load project context once per turn ([b56e85a](https://github.com/casonadams/rho/commit/b56e85a5e581f7b38bc70ee30470694f45ead1ea))
* **engine:** send the prompt after compacting, and share one compaction policy ([b3bebd5](https://github.com/casonadams/rho/commit/b3bebd58ba97d0f76664f5305ba4bafca33308a4))
* **hooks:** send turn_end status as completed, like the run summary ([fb269fe](https://github.com/casonadams/rho/commit/fb269fe6e0b0a3054a31b225e47ece0a4ec49b88))
* **hook:** withhold tool output when the tool_result hook fails ([43c7a99](https://github.com/casonadams/rho/commit/43c7a9975f35470194b84809e84e2d3e13257397))
* **jobs:** keep a finished run from overwriting a rerun under the same id ([8340808](https://github.com/casonadams/rho/commit/8340808d736add55815f965822e24f417cb9d4bc))
* **lsp:** match workspace symbol servers against the canonical workspace path ([910ddc2](https://github.com/casonadams/rho/commit/910ddc2e362588035036e9f1042c68ce34fc8fd8))
* **mailbox:** defuse notice tags in every notice heading and report undeliverable focus messages ([740fd6e](https://github.com/casonadams/rho/commit/740fd6e7a3994abeb8f7f5af007db465b175e82a))
* **mailbox:** never refuse an awaited answer or a system notice at capacity ([ac834df](https://github.com/casonadams/rho/commit/ac834df5359770844a13d177ff7e29956550f9a7))
* **mcp:** answer server pings and stop dropping header and notification failures ([da829e9](https://github.com/casonadams/rho/commit/da829e9439f8e737adf24d47903d012d1d020d8d))
* **mcp:** bind OAuth tokens to the server URL they were issued for ([1565471](https://github.com/casonadams/rho/commit/15654715bdd330b8eaa48d7b4ab257cfe0e8b693))
* **mcp:** do not resend a tool call lost after it was sent ([907bae4](https://github.com/casonadams/rho/commit/907bae4a7c604b1c6a1a5dbab77f20adf1eb359e))
* **mcp:** include oauth, transport, mode and tool filters in the approval hash ([86bb520](https://github.com/casonadams/rho/commit/86bb520ede4d8a0d63ffe020710318f1a8e04357))
* **mcp:** refuse to start unapproved project servers in rho mcp test ([bbd4ba5](https://github.com/casonadams/rho/commit/bbd4ba50b55d8e2bb6be6de5465ef1b45098c545))
* **net:** block NAT64, 6to4, Teredo, multicast and reserved ranges in the private-network filter ([d338f79](https://github.com/casonadams/rho/commit/d338f792c5096f5260d6073b4f3bfa75756af246))
* **openai:** keep every tool result and image, and surface in-stream errors ([65d86bb](https://github.com/casonadams/rho/commit/65d86bb489bdd9d13bdad5cd1a277752e6595a6d))
* **pages:** deploy only when www changes ([4db5ffe](https://github.com/casonadams/rho/commit/4db5ffe081145366d7cbd53579fa6a26423a3b8b))
* **permission:** detect redirects to quoted &digit filenames as file writes ([4e0af41](https://github.com/casonadams/rho/commit/4e0af41c37ddae2df452d50d471bd9bbc8952ff9))
* **permission:** judge critical rm on argv and resolve leading $HOME/$RHO_HOME in path checks ([0a52756](https://github.com/casonadams/rho/commit/0a52756f0291741ddb4a217b4a9c50c9674d786d))
* **permission:** match bash deny rules against normalized commands ([5000c46](https://github.com/casonadams/rho/commit/5000c4664fbf79c603672c18cf837b5ce65f9945))
* **process:** kill the process group when a drain timeout follows a reaped shell ([f9e04af](https://github.com/casonadams/rho/commit/f9e04afd0b89b4f7b9065bc76f39ed311c600c28))
* **provider:** keep malformed tool-call arguments raw and treat empty input as {} ([e7e6a91](https://github.com/casonadams/rho/commit/e7e6a91c7c280d093d62d7281431fda2b6ce36b3))
* **providers:** ChatGPT incomplete reasons, one key lookup, Gemini usage once, mocks out of release ([4248405](https://github.com/casonadams/rho/commit/42484050be85c264591371f8e464871a11d66434))
* **providers:** treat a stream that ends early as a failure, and share one Google parser ([4803e29](https://github.com/casonadams/rho/commit/4803e29b9abfed64d964c60d683cd31bf7413238))
* register /wt and /worktree in slash autocomplete and /help ([1069a51](https://github.com/casonadams/rho/commit/1069a519563cf0ed40fba65daf3169a7090f77c1))
* **repl:** ask about summarizing an abandoned branch without leaving the TUI ([7c3fa90](https://github.com/casonadams/rho/commit/7c3fa90245c912403d3020c1eb69ba5268ef3a7f))
* **repl:** carry selector choices as values, not display text ([f2801d2](https://github.com/casonadams/rho/commit/f2801d2742dd4591054ae5b32bcb50ce6cb22209))
* **repl:** change the session model only when the switch succeeds ([966bc15](https://github.com/casonadams/rho/commit/966bc1589a09fceadc13b492c05867cb27eeb4ed))
* **repl:** report a branch-summary read error, and test direnv without a test-only trait method ([13454e6](https://github.com/casonadams/rho/commit/13454e67bec2d84533b1b2138ef516e16da83fbe))
* **repl:** report failed line-mode commands instead of dropping them ([cdd5cb0](https://github.com/casonadams/rho/commit/cdd5cb031f3e8a1dbc084e16839ff1310000ea57))
* **repl:** require a second Ctrl+D before deleting a session in the resume picker ([c601787](https://github.com/casonadams/rho/commit/c601787c6a8a307a0e9cdc804cd5a0735517eda8))
* **rpc:** bound streamed output for a stalled client ([d0a8fb7](https://github.com/casonadams/rho/commit/d0a8fb778a2f2f5c7546b72f1939c308d690d915))
* **rpc:** record cancellation on every abort path, end each run once, place truncation markers where text was dropped ([7540858](https://github.com/casonadams/rho/commit/75408583318a18ad306389e19fd4d50f9ec1b5d8))
* **rpc:** treat unrecognized tool_response decisions as denial ([6dab610](https://github.com/casonadams/rho/commit/6dab61059a9a62011ad695847283bfe7c3159936))
* **search,worktree:** address PR [#79](https://github.com/casonadams/rho/issues/79) review findings and collapse resume status ([6f3e26d](https://github.com/casonadams/rho/commit/6f3e26dce66a6f7fc3ec4029b9c1d91d317be315))
* **session:** keep the session log loadable when an append is cancelled or fails ([cac99d7](https://github.com/casonadams/rho/commit/cac99d73ee7be5199759de81151eafae8243f215))
* **session:** reject switching to an unknown conversation node ([935f709](https://github.com/casonadams/rho/commit/935f709cd2b8a4fd1c967081853bbf123d80d0b6))
* **session:** share one in-memory state per live session path ([2713639](https://github.com/casonadams/rho/commit/2713639fefd9c89748a7824c9670e9da695a1456))
* **session:** skip pruning session files held open by another process ([7408586](https://github.com/casonadams/rho/commit/7408586851427751bec9422e04f41dce5ee82d13))
* **session:** stop a stale handle claiming an upgraded session, and rewind atomically ([570b6f8](https://github.com/casonadams/rho/commit/570b6f8fb3fbf8d3a6d2fa877235ed3ec8205d85))
* **subagent:** credit undo and lsp changes to the subagent ([acf5d0a](https://github.com/casonadams/rho/commit/acf5d0aebf860b6b881318cc285b734ac0b266e4))
* **subagent:** give every round a mailbox so its background work has an owner ([a433d90](https://github.com/casonadams/rho/commit/a433d90a5e90c1fef0172bc2067257e63c7fc4ad))
* **subagent:** keep the configured direnv options in subagent and worktree tools ([2ddda09](https://github.com/casonadams/rho/commit/2ddda09d9216da0931a083b83ff67045a6aa05cd))
* **subagent:** show write and bash cards live in a focused subagent like the parent ([a9070e6](https://github.com/casonadams/rho/commit/a9070e6a45ed900187ad80d4891f66ad5ce06091))
* **terminal:** write a session hint for Linux pty terminals as pts-N ([9baa610](https://github.com/casonadams/rho/commit/9baa610851b80013f4c3df487fc46adeac89f968))
* **test:** isolate antigravity endpoint test from host env and add fast make install ([599f15b](https://github.com/casonadams/rho/commit/599f15b84e9595fec91cc27997156430be625260))
* **test:** isolate antigravity endpoint test from host env and add make install ([8331d55](https://github.com/casonadams/rho/commit/8331d553fd98bcd34cb85c8d99eff6481d5e33aa))
* **tools:** never follow symlinks when sweeping bash log artifacts ([5f7cafb](https://github.com/casonadams/rho/commit/5f7cafb0c887a99f7e82c78542cb0392cd7c13a3))
* **tools:** report image crashes, number previews like read, and page web_fetch honestly ([03b68ac](https://github.com/casonadams/rho/commit/03b68ac90389922cad052fd1307d543f4e5ad8b4))
* **ui:** compose emphasis flags and refine highlight scope rules ([b613e77](https://github.com/casonadams/rho/commit/b613e77ea7ad9ccab1c6cbe6364a1987fdca4257))
* **ui:** emit OSC 0 for terminal and tab titlebar updates ([3b58121](https://github.com/casonadams/rho/commit/3b58121bbe31fbea7babe7fffc1a5c2a6b53131e))
* **ui:** keep bash cards from shrinking, label live time Elapsed, end cancelled subagent previews ([44b717f](https://github.com/casonadams/rho/commit/44b717fe327bcad69cf4a801ee48944fba4b8077))
* **ui:** keep one blank row between any tool card body and its duration ([d2f4e15](https://github.com/casonadams/rho/commit/d2f4e15d7333c140e15714ee275a7076d0a327fa))
* **ui:** keep text style across streamed output writes ([1b748ab](https://github.com/casonadams/rho/commit/1b748abb57c8e3b9e071ebd603ceb92a7e4c4a0d))
* **ui:** keep the collapsed edit card at a fixed height ([1890181](https://github.com/casonadams/rho/commit/1890181aefc9b60819d9e86fe7122dc74c75b15b))
* **ui:** keep the running tool, indentation, typed input and aborted edits intact ([d9fb9e1](https://github.com/casonadams/rho/commit/d9fb9e159cfdff76b672f282d1284bce600ae8b1))
* **ui:** keep the tracked text style to one bounded sequence ([ee0c585](https://github.com/casonadams/rho/commit/ee0c585ebbb4da58bb19ec39c2b8875881db9b80))
* **ui:** number a large streamed write by its file lines ([f3903cd](https://github.com/casonadams/rho/commit/f3903cdfa4672f8ebd3aa168e5f49411c86a00bb))
* **ui:** pin input and footer to the last terminal row ([0137303](https://github.com/casonadams/rho/commit/013730398d7d6d95c3505e2cc7f0c931d4c86799))
* **ui:** polish A2UI modal layout, text fields, choice alignment, and widget suppression ([0c7037a](https://github.com/casonadams/rho/commit/0c7037ac141e4cdcbadb2a3adf2830071779b73b))
* **ui:** state edit and write counts once in the card header ([42f2185](https://github.com/casonadams/rho/commit/42f21851d006de1f2e99d4621334cf6d9054fdbf))
* **ui:** stream edit cards live and render shown agents like the main agent ([8411d5e](https://github.com/casonadams/rho/commit/8411d5e733b59b4fa044d00c82ee9448c89768f3))
* **ui:** use transparent scope-based syntax highlighting ([52e22f3](https://github.com/casonadams/rho/commit/52e22f32afa3066a82ffaa9fd7d2abd1cd52a052))
* **ui:** use transparent scope-based syntax highlighting ([1f809fd](https://github.com/casonadams/rho/commit/1f809fd31fcad53491e80d85888e3e3212df5d95))
* **update:** extract zip release assets for windows self-update ([fe3f9a2](https://github.com/casonadams/rho/commit/fe3f9a2d46336e3f26d230bfbecefb52d0b9258e))
* **web_search:** label relaxed results with the query that found them ([47832bb](https://github.com/casonadams/rho/commit/47832bb3e866da45b0822402540dbd65fc008262))
* **web:** cap PDF stream inflation before extraction ([3e8c6dc](https://github.com/casonadams/rho/commit/3e8c6dcd6d7309bff46d89b082612489036be715))
* **web:** extract only outermost main/article elements to keep HTML extraction linear ([3b40e94](https://github.com/casonadams/rho/commit/3b40e9415c3ff0d93b090a02f5a6842c02f473bd))
* **web:** support feed-rs 3.1 jiff timestamps ([33c90db](https://github.com/casonadams/rho/commit/33c90db467dce50a39d8516db9184100b978729f))
* **workflow:** cap the summary output and stop line mode printing it twice ([91a1313](https://github.com/casonadams/rho/commit/91a1313acf8b7d892a8556cb103d9ef6b6f53edb))
* **workflow:** clear steps in untaken choose branches so they read as empty ([3a32409](https://github.com/casonadams/rho/commit/3a324090b28a1c45755524f97b2763c3e64f1dd8))
* **workflow:** each result attribute, text outputs, and audit digest ([40010c0](https://github.com/casonadams/rho/commit/40010c0a2fe8d909ecf2dfb24f0fc7310ad6f452))
* **workflow:** reject mutually recursive workflow calls at load ([21e4887](https://github.com/casonadams/rho/commit/21e4887f24ea403d692736370674bdff4321aae1))
* **workflow:** reject references to each-body steps from outside the each ([983a2ac](https://github.com/casonadams/rho/commit/983a2acb08085e114ca70137ce4f19d7eac94e2e))
* **workflow:** type during a run and stop cancelled agents faster ([b47826e](https://github.com/casonadams/rho/commit/b47826eacd2b6f3226ab1d7d1f3efea50f0dcf47))
* **worktree:** keep branches when restore races or metadata is unreadable ([22e6b62](https://github.com/casonadams/rho/commit/22e6b62cd36b2e0af7dc4425b56e225d8f1c308d))


### Performance Improvements

* **agents:** skip viewed agent resync when the monitor is unchanged ([f709c69](https://github.com/casonadams/rho/commit/f709c693ab03ed7ca53ef2ca08dbf0fcb8cb1b84))
* **bash:** shape timeout and background output on the blocking pool ([361f1b9](https://github.com/casonadams/rho/commit/361f1b98046bba3de9da89afd3287f026575ed20))
* **engine:** bound subagent snapshots, MCP and LSP queues, quota scans and review diffs ([8e1eb3c](https://github.com/casonadams/rho/commit/8e1eb3caa0d20d33bf2036b2d08b1ce1bded950e))
* **engine:** parse streamed tool arguments once, throttle edit previews, bound read ([4fa422a](https://github.com/casonadams/rho/commit/4fa422af4fec4aecea02a7f04bc6e3eab7f4c77a))
* **engine:** share the history with each model request instead of copying it ([61d5e7f](https://github.com/casonadams/rho/commit/61d5e7f4c7aff00c1b83df5ff76cf449fc4c507e))
* **engine:** wake waiting agents on events instead of a 250ms tick ([731b196](https://github.com/casonadams/rho/commit/731b19683050fa7a9b8963b18cd2152e8109077b))
* **provider:** resolve native decision keys off the async runtime ([291584d](https://github.com/casonadams/rho/commit/291584d09be09a7434ee83394faf7f22ef65090c))
* **prune:** keep token counts cached across prune passes ([ea3fcfa](https://github.com/casonadams/rho/commit/ea3fcfaa631e9b47d0d3f0875d225ee136c8f01d))
* **repl:** settle resizes, replay agent views incrementally, keep blocking work off the UI loop ([ffa87e0](https://github.com/casonadams/rho/commit/ffa87e07517b4a925b6aa3484d90a39969c08937))
* **session:** list sessions without loading them, append without rebuilding history ([0502d8e](https://github.com/casonadams/rho/commit/0502d8e62119827add8fb675743b0f0155525606))
* **session:** stop keeping audit events and subagent transcripts in memory ([5bfe505](https://github.com/casonadams/rho/commit/5bfe505bc35399ac397e61efcfcd435b8a9081a9))
* **tokens:** grow the message token cache to fit the scanned history ([6412645](https://github.com/casonadams/rho/commit/6412645cd3abdcb205529fd74c4d3f0d36614739))
* **ui:** cache the running tool card and highlight only what is shown ([0ffdf05](https://github.com/casonadams/rho/commit/0ffdf0533801cd80543e7a26ace110cdae6d6828))
* **ui:** coalesce bursts of terminal resize events into the final size ([b98e854](https://github.com/casonadams/rho/commit/b98e854b8176e4b69d653c55237a03a41d186321))
* **web:** bound the fetch cache by bytes as well as entries ([7dd9938](https://github.com/casonadams/rho/commit/7dd99384c7f0eec2de3a12a8f786b3e035971778))


### Miscellaneous Chores

* release 0.18.0 ([dc90861](https://github.com/casonadams/rho/commit/dc908619e4bad98271b22a0f59db633692e54d66))

## [0.17.0](https://github.com/casonadams/rho/compare/v0.16.0...v0.17.0) (2026-11-23)


### Features

* **bash:** summarize failing tests when output is clipped ([d059458](https://github.com/casonadams/rho/commit/d059458a1d1ce196fc35cde6dfbb137720b97970))
* **edit:** show changed regions in the edit result ([1f7299f](https://github.com/casonadams/rho/commit/1f7299f72adc4c286419fce1976e9fce148c4f36))
* **engine:** tell the model when context usage crosses 50, 75 and 90 percent ([b156822](https://github.com/casonadams/rho/commit/b156822906b64358519530e8d985fccf89d4e551))
* **lsp:** add language server integration for any configured language ([b815424](https://github.com/casonadams/rho/commit/b815424321d7bf4a2998f813bafac805b2eb2b64))
* **lsp:** add tools.lsp.enabled, injectable builder manager, exit shutdown hook and docs ([ec0647e](https://github.com/casonadams/rho/commit/ec0647e9343197dad8fdbdef81fd4dad6ae5f777))
* **lsp:** deferred diagnostics, watched-file notices, code_actions, format, indexing hint ([47bc0a3](https://github.com/casonadams/rho/commit/47bc0a3d25326ff663ba4dc79f67e39301666b15))
* **process:** clean up children on SIGTERM, SIGHUP and panic ([767e2b4](https://github.com/casonadams/rho/commit/767e2b498e6d00091bf93b941e7df6f641a4f254))
* **prompts:** let user and project instructions override default guidelines ([4a1c35a](https://github.com/casonadams/rho/commit/4a1c35aa341a2d4ae91587c90c28ba350d4310e2))
* **rg:** add context lines and multiline matching ([796df83](https://github.com/casonadams/rho/commit/796df838cb2d5a1171e6f41e6872bc1cc92e405f))
* **subagent:** finish tasks with a complete_task report ([59ebb35](https://github.com/casonadams/rho/commit/59ebb3554c0c319c51c5d6aeb16f3b8f74a9fc53))
* **subagent:** give subagents the lsp tool in their worktrees ([39db881](https://github.com/casonadams/rho/commit/39db88127c74f26e5c47075a29003b625d823e73))
* **tools:** add memory tool for notes that persist across sessions ([f0b64a5](https://github.com/casonadams/rho/commit/f0b64a55a5a901f3dc33d8fbdcdb49ce61d73714))
* **tools:** add terminal tool for interactive programs ([6364b57](https://github.com/casonadams/rho/commit/6364b574dccba773108424b3616f866fa292e1da))
* **tools:** add todo tool that survives compaction ([8bf0cad](https://github.com/casonadams/rho/commit/8bf0cad32904f1b8871a53d50e1a5fcc5b152008))
* **tools:** add undo for the session's own edits and writes ([53410be](https://github.com/casonadams/rho/commit/53410be34e1afff40f164729a23f5bb3eb05a157))
* **tools:** add wait tool, start subagents in the background, nudge off sleep polling ([fe5fad0](https://github.com/casonadams/rho/commit/fe5fad061b1626c0060534ca06ce7c37364ea2ca))
* **tools:** window long bash output and tighten tool prompts ([ff1f2d2](https://github.com/casonadams/rho/commit/ff1f2d2ffd85f637429ab988cd203626689bdc7e))
* **worktree:** review added code for smells and duplication on diff and merge ([7a32912](https://github.com/casonadams/rho/commit/7a32912954474087f7cd92a3561e9d76c8ed2da2))


### Bug Fixes

* **auth:** offer the /login provider list in rho login ([42de8f9](https://github.com/casonadams/rho/commit/42de8f91709e47a5d869e38189e811001ac795ee))
* **bash:** summarize failing tests off the async runtime with bounded tracking ([aea6f48](https://github.com/casonadams/rho/commit/aea6f48f072acbd09f75d70046a50be00da330fb))
* **engine:** keep todo lists readable under context notices and escape memory notes ([7050c3a](https://github.com/casonadams/rho/commit/7050c3a12bb9a16db087fd1795b4bab1a0ccda47))
* **engine:** prove and fix audited process, bash, compaction, pruning and rg defects ([50723e4](https://github.com/casonadams/rho/commit/50723e405bcd1f2fc8d02f07effdc610a0ed14a2))
* **lsp:** announce an undone file once ([88d073b](https://github.com/casonadams/rho/commit/88d073bedef0d2bd1cb1359d5c0b1e8c1effafbd))
* **lsp:** explicit diagnostics requests start servers in untrusted projects ([7f4c3ec](https://github.com/casonadams/rho/commit/7f4c3ecc95b6c5fc3b366e508a8f243408881603))
* **lsp:** gate auto-start on trust, add shutdown, idle reaping, config reload and document limits ([0b53907](https://github.com/casonadams/rho/commit/0b5390755be99070bf6dd81bc619d780f165ddc3))
* **lsp:** harden server I/O, renames, and project trust ([cf80d83](https://github.com/casonadams/rho/commit/cf80d83f53087f3a2b8f01d412a377a3e470473e))
* **lsp:** make rename safe, undoable and atomic; tighten read, pruning, memory and notices ([7d2746f](https://github.com/casonadams/rho/commit/7d2746f0d412ea38de9a32dbf7428cd8be8aeff0))
* **lsp:** omit empty action kind and stop worktree servers when a round is dropped ([4716dd9](https://github.com/casonadams/rho/commit/4716dd91335961f10c0d05661194556401e456ca))
* **lsp:** prove and fix audited protocol, framing, path, env and edit defects ([e21d6d5](https://github.com/casonadams/rho/commit/e21d6d531fc0577e1a7ae7b5dceef9ec74c4dad9))
* **lsp:** skip diagnostics reports for files outside the workspace ([41d03a3](https://github.com/casonadams/rho/commit/41d03a35f5dc692668c4f03169134fe15efe3650))
* **lsp:** wait for a server to stay idle before reporting diagnostics clean ([54c751d](https://github.com/casonadams/rho/commit/54c751dc29ed66b83c012da2eb8664903ea29a63))
* **memory:** lock note files and keep lines that are not notes ([4027a11](https://github.com/casonadams/rho/commit/4027a11fdb9c6ec7f0cd85ef6df30795c4244248))
* **models:** read ollama-cloud context windows from /api/show ([512afcc](https://github.com/casonadams/rho/commit/512afcc1fd859d71740a4d3f8e00d253a84aa66f))
* **process:** exit promptly on signals; make test and cleanup paths leak-free ([8598493](https://github.com/casonadams/rho/commit/8598493520b25fdc3d81d9f4b2598893f9812640))
* **process:** keep language and MCP servers alive when a turn is cancelled ([16b10ac](https://github.com/casonadams/rho/commit/16b10ac9b0eca498381618797eac0d8ca01b01d5))
* **release:** make the test-support crate path-only so rho-harness-core can publish ([2809ff4](https://github.com/casonadams/rho/commit/2809ff4cd588450f771efe2e6aeacd7e1e311970))
* **repl:** keep the provider that listed a model ([da63b13](https://github.com/casonadams/rho/commit/da63b137092d6e5986b191cd3d07e5d00fdee5cd))
* **repl:** keep the provider that listed a model ([#66](https://github.com/casonadams/rho/issues/66)) ([d576a33](https://github.com/casonadams/rho/commit/d576a33f752138e1bfa7bfed6009a1a45a947817))
* **repl:** record only typed prompts in prompt history ([f2d16d5](https://github.com/casonadams/rho/commit/f2d16d5f52e1e55f4b478a6ae41a1c3c84196ec8))
* **rpc:** fetch a provider's model list after logging in to it ([8cf6675](https://github.com/casonadams/rho/commit/8cf66757cd17ef7fe4be913150acd1d3f888e75c))
* **rpc:** load live model lists and keep the model when set_model fails ([4238591](https://github.com/casonadams/rho/commit/4238591b720469e15f03f377248202effffc47a2))
* **subagent:** default custom agents to read-only tools and never give them lsp ([748716a](https://github.com/casonadams/rho/commit/748716a8ea347860d89fc3bf4c21d84b5345d08a))
* **subagent:** keep the session provider that lists a subagent's model ([a52ab45](https://github.com/casonadams/rho/commit/a52ab459a6c6f810d858bc756e1fb0e101430126))
* **subagent:** read-only lsp also hides format and applying code actions ([31f2846](https://github.com/casonadams/rho/commit/31f2846e912576b45cb0b474b4237ebe9ed9930c))
* **terminal:** harden pty sessions, keys, waits, scrollback and process cleanup ([3ee3fb3](https://github.com/casonadams/rho/commit/3ee3fb358aeb0560ca0a30718d58dee062378d00))
* **test:** reap killed children before checking their process group is gone ([75dbce8](https://github.com/casonadams/rho/commit/75dbce8edb35cb259cf907cd9168e389b35606ac))
* **test:** stop tests killing each other's children and release session locks held by forked children ([db2b480](https://github.com/casonadams/rho/commit/db2b48082bf4adf9d5c1087e9d1cfe0239d4aafd))
* **tools:** global undo budget, preview truncation, secret-safe memory, todo validation ([849ea6f](https://github.com/casonadams/rho/commit/849ea6ff9068b11d12ceecefbfbeefb1ec4115f1))
* **tools:** honor .gitignore outside a git repository in fd, rg and the workspace snapshot ([a9bf139](https://github.com/casonadams/rho/commit/a9bf13931adf433502df89c96fa56cccea835a48))
* **tools:** pluralize "empty directory" in undo output ([1fbf9bc](https://github.com/casonadams/rho/commit/1fbf9bc7136843be72c082a9afa4a547212a0763))
* **tools:** prove and fix audited rename, undo, memory, todo and subagent defects ([c320cae](https://github.com/casonadams/rho/commit/c320cae3c15f11e7d0c672f05ef4e2f27e57951c))
* **undo:** never delete unreadable files, keep history on failed restores, bound memory ([63e2cf1](https://github.com/casonadams/rho/commit/63e2cf121a4793de0e99dc0ee0c50ddb5839be71))
* **undo:** resync open documents after an undo so stale diagnostics clear ([2a64aa5](https://github.com/casonadams/rho/commit/2a64aa5c69d86cb2f47d79b6a4f172e3b927e00a))


### Performance Improvements

* **test:** advance a paused clock in mcp pool idle-reap tests ([100d79b](https://github.com/casonadams/rho/commit/100d79bac5388015082fdbbb13eb962332e65563))
* **test:** sweep bash logs on a detached thread and skip fsync in tests ([ab357f0](https://github.com/casonadams/rho/commit/ab357f0b9985c012d3adf4c236485012e961b9e4))


### Miscellaneous Chores

* release 0.17.0 ([41a8874](https://github.com/casonadams/rho/commit/41a88745cc4cbf9ededbaaa0a68688c40202ed33))

## [0.16.0](https://github.com/casonadams/rho/compare/v0.15.0...v0.16.0) (2026-11-22)


### ⚠ BREAKING CHANGES

* **engine:** an unset thinking_level now means medium instead of off; set thinking_level = "off" to keep the previous behavior.

### Features

* **claude:** cache-aware pruning and configurable prompt-cache retention ([32c04a3](https://github.com/casonadams/rho/commit/32c04a3b4782c8ce301f5097f6aa0cd27cf5b5f8))
* **metrics:** record prune decisions in run summaries ([96a9455](https://github.com/casonadams/rho/commit/96a945530b1ea5b96dc9739b63d7cbe555a44428))
* **thinking:** default to medium and keep subagents in sync ([c01173f](https://github.com/casonadams/rho/commit/c01173f048399ae8160dc30ba95f4ed9b134635f))


### Bug Fixes

* **antigravity:** omit temperature for Gemini models ([48b2314](https://github.com/casonadams/rho/commit/48b23148ae6b3d927f88bc19437a5cb3204c4e8d))
* **auth:** build ChatGPT credentials through the shared OAuth helper ([c7e5c8e](https://github.com/casonadams/rho/commit/c7e5c8e2c45f428a621564da0744782ea01bf961))
* **compactor:** treat the prompt cache as cold after compaction ([d1e8401](https://github.com/casonadams/rho/commit/d1e8401b3333ce62cba9006fa226e3418e8de259))
* **engine:** build the subagent fallback model with short cache retention ([45caea8](https://github.com/casonadams/rho/commit/45caea873e2e299baa1984c1f79d6c50b7560436))
* **engine:** track prompt cache per model and harden model changes ([67bf7be](https://github.com/casonadams/rho/commit/67bf7bedc11cec8d2c1030203541f6bf53c71d35))
* **permission:** report a guard model that cannot be built ([6bd8c86](https://github.com/casonadams/rho/commit/6bd8c865f1ccce84ac6d4052e28032cae304e35a))
* **providers:** fail locally when a credential cannot be sent as an HTTP header ([a57cb91](https://github.com/casonadams/rho/commit/a57cb91264082ccf69439c1d56f33df7167ff14d))
* **subagent:** count cached and written tokens in the run footer ([a382d48](https://github.com/casonadams/rho/commit/a382d48c49788e503c3894e758e6785d480459b2))
* **subagent:** use the 5m prompt cache for subagent models under auto retention ([40aacfd](https://github.com/casonadams/rho/commit/40aacfd48c8c005ee37eda890f11d12523eef6e3))


### Performance Improvements

* **tools:** shorten bash footers, job notices and pruned-result stubs ([33b17ab](https://github.com/casonadams/rho/commit/33b17ab970a428bb46cad5a977b4cca76372dff8))

## [0.15.0](https://github.com/casonadams/rho/compare/v0.14.0...v0.15.0) (2026-11-21)


### ⚠ BREAKING CHANGES

* **models:** models-store.json is no longer read or written, there is no built-in default model, and `--provider X` without `--model` no longer picks a hardcoded model for X.

### Features

* **auth:** stay logged in to several accounts per provider ([c467d13](https://github.com/casonadams/rho/commit/c467d13c748c862b394bddde6faceba97149679a))
* **models:** fetch model lists and context windows live from providers ([650ce71](https://github.com/casonadams/rho/commit/650ce71a7898678f4f79fcd64ad6ad654e970c8b))
* **tools:** page rg and fd results and group their output ([a3e7cb4](https://github.com/casonadams/rho/commit/a3e7cb42e4569176840924f0302118e2aaee7140))


### Bug Fixes

* **hooks:** keep bash timeout and background in the rtk rewrite ([da6de09](https://github.com/casonadams/rho/commit/da6de0924c1111578fdd071d8352b3a3a61ae439))
* **provider:** report canonical provider names from every client ([bd655aa](https://github.com/casonadams/rho/commit/bd655aaebc40b1a97424f1fcf9711d9bfbfa1eb3))
* **quota:** fetch quota for every token and inject quota endpoints ([cf2e2bb](https://github.com/casonadams/rho/commit/cf2e2bbbf4fdf4cb8b0d6ed8ff642a98eb43847b))
* **repl:** leave the model unselected instead of opening the selector on startup ([2a55899](https://github.com/casonadams/rho/commit/2a558994fb4b719636b5b93cbb27bd89f3fd841d))
* **repl:** save role models through ModelRoute ([34c29d8](https://github.com/casonadams/rho/commit/34c29d86fcf3f07dd27e0f9995a960e22f5d9bc2))
* **repl:** standardize model names on provider/model across selectors ([9386f8b](https://github.com/casonadams/rho/commit/9386f8be30c4c52e90d8f0b520fc6aee9b971318))
* **tools:** drop the fd search root from listings and shrink rg/fd pages to 20KB ([f640a39](https://github.com/casonadams/rho/commit/f640a393443f404274edbd58c042cd6857c37896))
* **tools:** stop repeating fd directory headers and drop rg/fd artifact spills ([22c433a](https://github.com/casonadams/rho/commit/22c433a6926b9286aa8be5498ee69fbdc05b33e6))
* **usage:** report input tokens without cached tokens from every adapter ([28cb937](https://github.com/casonadams/rho/commit/28cb9378c232ad567758784572250c65f6e0d60b))

## [0.14.0](https://github.com/casonadams/rho/compare/v0.13.3...v0.14.0) (2026-11-20)


### Features

* **models:** add gemini-4 carbon, neon, and hydrogen models ([3854c57](https://github.com/casonadams/rho/commit/3854c57b2a35991b71c959f966fe23dd0c3f44d8))
* **models:** add gpt-6.2 astra/sol and gpt-6.1 terra, use 1.05M openai context ([f1df5ab](https://github.com/casonadams/rho/commit/f1df5ab1085a6d3c6a9e5543edf9d2436aa070f1))
* **models:** match pi context windows for ChatGPT login gpt-6 models ([a407a57](https://github.com/casonadams/rho/commit/a407a57c9c9727d01e193f40a553edc757bf511f))

## [0.13.3](https://github.com/casonadams/rho/compare/v0.13.2...v0.13.3) (2026-11-20)


### Features

* **agents:** full-screen agent view that can message the agent ([500e0c0](https://github.com/casonadams/rho/commit/500e0c0bcb49fe733b6170f24e23a193f692782e))
* **agents:** render the agent view like the main transcript ([f15ee06](https://github.com/casonadams/rho/commit/f15ee0635ff7ae55747540fedf9eac2999f39809))
* **agents:** show a subagent in the main terminal in place of the main agent ([7eda9bd](https://github.com/casonadams/rho/commit/7eda9bd389990b494c5398b51ba5fd4f86c2a7f2))
* **agents:** stop one subagent from the Agents list and count running agents in the footer ([fd71ad7](https://github.com/casonadams/rho/commit/fd71ad701c5f522502c143aa313c793d47582e0a))
* **mailbox:** typed envelopes and per-agent mailboxes ([b4dfefc](https://github.com/casonadams/rho/commit/b4dfefce2088f710197d179b0b8c4ebca8d8387e))
* **subagent:** compact a subagent's conversation when it overflows the context ([d524fe9](https://github.com/casonadams/rho/commit/d524fe92439813a729ea8ed76a52446d946a3213))


### Bug Fixes

* **bash:** keep terminal colors out of full output logs and kill fork-race stragglers on macOS ([623fba5](https://github.com/casonadams/rho/commit/623fba5a76d92b4671c8a863831d3edb32a2c6ec))
* **provider:** send compaction summaries to Claude and Antigravity ([085ee4e](https://github.com/casonadams/rho/commit/085ee4e55a900564b44f8d656e8c33853ea0b4c4))
* **subagent:** explain pinned-model errors, keep continuation settings, sturdier parsing ([de1ddf0](https://github.com/casonadams/rho/commit/de1ddf0b6c09b80c464392949bb4c5563420a240))
* **subagent:** fixes from reviewing the shared-loop migration ([64a647f](https://github.com/casonadams/rho/commit/64a647fe208128dd76cce5ada2422fd9c95d70e1))
* **subagent:** keep subagent state across rebuilds, honor last-turn answers, sweep bash logs ([db325fb](https://github.com/casonadams/rho/commit/db325fbcb0d4bfd5721d732f546b070066617727))
* **subagent:** one job completion path, workflow round cap, cooperative stop, worktree notes ([68bf6c1](https://github.com/casonadams/rho/commit/68bf6c1823a7c33cf3ab121d10f2160e2764f30d))

## [0.13.2](https://github.com/casonadams/rho/compare/v0.13.1...v0.13.2) (2026-11-20)


### Features

* **subagent:** run in parallel, background long rounds, steer, and add personas ([9ee3e63](https://github.com/casonadams/rho/commit/9ee3e637d3090143bc88d5201e6fede6f8cc02cb))


### Bug Fixes

* **jobs:** scope background work to its session and keep bash color out of the model ([61ed88e](https://github.com/casonadams/rho/commit/61ed88ec84ab0f078bc034a3a92ab4bf19e4bf06))
* **jobs:** stop the session's background jobs when a turn is interrupted ([1b1d9b7](https://github.com/casonadams/rho/commit/1b1d9b751350f937bdddf0d1db8960a22fe953ef))
* **mcp:** require approval only for project-defined servers ([466e152](https://github.com/casonadams/rho/commit/466e152c1e06ad36f2f0a7b05975c10d3e0171af))
* **subagent:** frame notices as untrusted, cap and clip background rounds, report model ([ac7e36d](https://github.com/casonadams/rho/commit/ac7e36d2827722042721438cace256ffddb0bb60))

## [0.13.1](https://github.com/casonadams/rho/compare/v0.13.0...v0.13.1) (2026-11-19)


### Features

* **fd:** mark directories with a trailing slash ([88edd7e](https://github.com/casonadams/rho/commit/88edd7e08f12c41b103120d3157e27216a4620f4))
* **rg:** print each match as a self-contained path:line: text row ([12d66a2](https://github.com/casonadams/rho/commit/12d66a2823c59b51e0a3b8785761270afbd321b6))
* **tools:** run batches of read-only builtin tool calls in parallel ([d8d3553](https://github.com/casonadams/rho/commit/d8d3553227aaf7d51741fc86f2790580c4f15f6f))


### Bug Fixes

* **process:** run commands in their own session so tty reads cannot stall a turn ([7950dc6](https://github.com/casonadams/rho/commit/7950dc6f9904771cecabadf6398ee2bc6a996d36))
* **read:** show oversized lines and empty files instead of erroring or pointing at bash ([21af987](https://github.com/casonadams/rho/commit/21af987edffb7838c33e43791d2e072db5bad4ad))
* **repl:** adapt line mode to reedline 0.53 CtrlC payload ([5399895](https://github.com/casonadams/rho/commit/53998953b411787a07e31c539cf1cdd06f433f3d))
* **tools:** accept quoted booleans and integers where the schema expects them ([3c7c889](https://github.com/casonadams/rho/commit/3c7c889b7ac805caf46d2aa74c5fae4975f5f317))
* **workflow:** isolate workflow commands from the controlling terminal ([e37aee5](https://github.com/casonadams/rho/commit/e37aee5e2914c9bd1c2cc4b225b52b78ba7f4e7a))

## [0.13.0](https://github.com/casonadams/rho/compare/v0.12.2...v0.13.0) (2026-11-19)


### ⚠ BREAKING CHANGES

* **workflow:** XML workflows started with /workflow
* the removed commands, tools and config keys above no longer exist; `read` output no longer carries a [path#TAG] prefix.

### Features

* **cli:** add rho stats for tool error rates and bash file edits ([364ba43](https://github.com/casonadams/rho/commit/364ba4345eb055da4dbfa57f7b6b04d82d515173))
* **engine:** serialize permission prompts and wire subagent model resolver ([ca75902](https://github.com/casonadams/rho/commit/ca759029f485d4a8c35d3a7451008d53fe715a3f))
* **mcp:** align MCP auth and tool exposure with oh-my-pi ([8b74c63](https://github.com/casonadams/rho/commit/8b74c63e99822ae00723fba72b16158872c5fc47))
* **mcp:** resolve !command values in HTTP server headers ([5cf3876](https://github.com/casonadams/rho/commit/5cf38768d915ad4dc7903a20541f9ac36bbde49c))
* **mcp:** restore OAuth sign-in for remote MCP servers ([54ce085](https://github.com/casonadams/rho/commit/54ce0857fc38a0b812ea40531f1edb0edc4e5c34))
* **platform:** record the session id per interactive terminal ([97cb541](https://github.com/casonadams/rho/commit/97cb54132d8684800d675abaed17b1087f6b2b96))
* **provider:** type provider errors and honor Retry-After ([54c39c5](https://github.com/casonadams/rho/commit/54c39c575c70a2b4444e9397cdaffd296b771227))
* **quota:** report quota used from 0% instead of remaining ([86257ca](https://github.com/casonadams/rho/commit/86257cacc7a5b49f6eacd0b7555f8336994c49ab))
* **repl:** print resume command on exit and title /resume rows by content ([4fa05e2](https://github.com/casonadams/rho/commit/4fa05e2f6ed9cbb52170e7ac188ba253b2e93c18))
* **subagent:** attribute bash changes, cover non-git workspaces, and catch every stale read ([43358cb](https://github.com/casonadams/rho/commit/43358cb20fb850bb0db36e0f480e90b9e1af2c7e))
* **subagent:** default to the smol model when configured ([c9acfd1](https://github.com/casonadams/rho/commit/c9acfd11024663e8c34fc520c383a3bb9bf30e3e))
* **subagent:** gate tool calls, add cancellation, model override and parallel runs ([57c766a](https://github.com/casonadams/rho/commit/57c766a7921d64139e1ca72de419255cdf5e3248))
* **subagent:** give the parent verifiable evidence for subagent and workflow work ([e6734d2](https://github.com/casonadams/rho/commit/e6734d2b566e163ae4c423c6c93466a12f955047))
* **subagent:** let subagents and the main agent talk through A2A tasks ([f3e8ede](https://github.com/casonadams/rho/commit/f3e8ede8f94ad9046cf4e746eebbb44d2382b627))
* **subagent:** name subagents and keep their work when they stop early ([b546edc](https://github.com/casonadams/rho/commit/b546edc924ccc321d350d139764d84b59f2c0edc))
* **tools:** steer file changes to edit and harden tool argument parsing ([26912f6](https://github.com/casonadams/rho/commit/26912f6b5d26148085ebd3000a9baca9f5cf1762))
* **tools:** suggest close paths when read, edit, fd, or rg miss a path ([37724f6](https://github.com/casonadams/rho/commit/37724f6b3d7861d74a62552bd77d98f7d7bd9377))
* **ui:** improve edit/write cards and show Took on every tool ([46e050a](https://github.com/casonadams/rho/commit/46e050a41a03a52220a90cb3be8ebf341aaf8222))
* **ui:** polish thinking, assistant, tool card, notice and input output ([a3d5612](https://github.com/casonadams/rho/commit/a3d56125b8b5c2f41b30e76b476d4e250f2b7665))
* **workflow:** add declarative workflow engine, /refine, and live agent viewer ([0c24e81](https://github.com/casonadams/rho/commit/0c24e8193f352c77f299dd6c419c5fd4efa92f0b))
* **workflow:** review refine diffs before committing ([8a46a96](https://github.com/casonadams/rho/commit/8a46a96683ed03c017b3191d8ffe62b32ccc6a18))
* **workflow:** show each agent's model in the viewer, report, and run log ([8c6a031](https://github.com/casonadams/rho/commit/8c6a031ad7c1adb334d583d5fae47215dcca5d14))
* **workflow:** XML workflows started with /workflow ([d3b3cfb](https://github.com/casonadams/rho/commit/d3b3cfbe8b37d6bfa5634017333a3f80804910d9))
* **worktree:** guarantee worktree cleanup and move checkouts to a private temp dir ([3050404](https://github.com/casonadams/rho/commit/30504042a8c77c23465870f691524ca74fabee7f))
* **worktree:** run every subagent and workflow in its own git worktree ([5c20323](https://github.com/casonadams/rho/commit/5c20323042beac6db2da3d4f721f8f3b65df537f))


### Bug Fixes

* **auth:** adopt rotated OAuth credentials from disk and surface refresh failures ([6c729c5](https://github.com/casonadams/rho/commit/6c729c5b36d643f40957294ced9d684ae8e8c881))
* **auth:** serialize OAuth refresh across rho processes ([5a40344](https://github.com/casonadams/rho/commit/5a4034476a5301453bbe947c0317dee4f408b353))
* **auth:** stop !command secret lookups from stalling or hanging ([e3fc6af](https://github.com/casonadams/rho/commit/e3fc6af109a00bc0bf07700c5f4a297bc5c3fac6))
* **claude:** replay signed thinking blocks and recover from empty completions ([b772c22](https://github.com/casonadams/rho/commit/b772c2222c735254e26387d1a73044910b36d525))
* **cli:** make rho stats classify bash edits and errors accurately ([0d6c878](https://github.com/casonadams/rho/commit/0d6c8781b0ea5aac9daae89be7f12c5f73d46071))
* **compaction:** compact past unfinished-turn checkpoints ([50c87c9](https://github.com/casonadams/rho/commit/50c87c9cbd908ecfe8b71d7ebeb2f3a945d7482c))
* **compaction:** ignore stale usage after pruning and share the limit source ([7ef81a8](https://github.com/casonadams/rho/commit/7ef81a806279b21e6f5928294d4e7c86b2589aac))
* **compaction:** tell users not to resubmit a prompt that was already saved ([6c92415](https://github.com/casonadams/rho/commit/6c92415c329d97cc54d8cd08e706f7d2d0c63262))
* **config:** stop reading user-level ~/.claude directories ([14d67cf](https://github.com/casonadams/rho/commit/14d67cf061eba7a23e5a1b7bcfa91db544a45e04))
* **engine:** drain queued display events before direct sink calls ([35e35f5](https://github.com/casonadams/rho/commit/35e35f5c23bf8cb967ad908de322cc079a759178))
* **engine:** join reasoning deltas verbatim ([7293c43](https://github.com/casonadams/rho/commit/7293c43b296561d2da7a2e8b76de7691c8eeccd0))
* **engine:** keep failed-turn work and retry dropped model requests ([1477d6a](https://github.com/casonadams/rho/commit/1477d6a06c02363a532497416975a138fd13691d))
* **engine:** persist each finished turn step as it completes ([d21f9d5](https://github.com/casonadams/rho/commit/d21f9d58533ad7511d8b41025b233a998358aa6a))
* **engine:** redact credentials split across streamed chunks ([0115431](https://github.com/casonadams/rho/commit/0115431582b3257373013f2e5c83a4701063194a))
* **permission:** decode JSON-encoded tool arguments before hooks and permission checks ([89a628d](https://github.com/casonadams/rho/commit/89a628dd17cccb9928c210ef633eb929b001fa70))
* **permission:** honor the action in inline-table rules ([bc994bf](https://github.com/casonadams/rho/commit/bc994bf175eb6b2a784dacdcee6031effb6e4e98))
* **permission:** resolve config dir through core so RUST_AI_HOME protects auth.json ([3b66e25](https://github.com/casonadams/rho/commit/3b66e25dd606df823efb247282c1db84f4bc8c7a))
* **provider:** classify quotas and long waits consistently across providers ([29c88db](https://github.com/casonadams/rho/commit/29c88db6e56d821a30d87f7e1f4e82ab6d426c60))
* **provider:** saturate oversized retry-after-ms instead of panicking ([8a86544](https://github.com/casonadams/rho/commit/8a8654454a868032c176990cd31a3b2027a5f0f1))
* **prune:** step the cutoff to keep the cache prefix and keep spill paths ([318914d](https://github.com/casonadams/rho/commit/318914da9576d9ce8098466eb2521199cd5a51d1))
* **repl:** honor ignore rules in file completion ([eb00927](https://github.com/casonadams/rho/commit/eb00927c7aa116af5f6633613fa87af0ac0c3889))
* **rpc:** reject compact while a turn is running ([3010bfe](https://github.com/casonadams/rho/commit/3010bfe54d6aa3d71e44b1fe3e2d107a8fc5ad9b))
* **session:** use real creation time and share resume row format ([0c4613b](https://github.com/casonadams/rho/commit/0c4613b5c2966ec618a3dcb1d364d1cc166ef9cc))
* **subagent:** keep head and tail of long parent messages ([0cc27b4](https://github.com/casonadams/rho/commit/0cc27b456f17da56834575d60e2f9358046a3f81))
* **subagent:** keep the workflow tool away from custom agents ([2320127](https://github.com/casonadams/rho/commit/232012713907d895656e2ecd67fc7f51bdf49ff9))
* **tools:** bound path suggestions and keep them off async threads ([44060a6](https://github.com/casonadams/rho/commit/44060a68a7fd986a381eb376e32c0aef84825b12))
* **ui:** animate the working spinner while /workflow runs ([e5cdf4c](https://github.com/casonadams/rho/commit/e5cdf4ccffd394c351db08bba2740bcb8ed4f008))
* **ui:** hold back line starts until their block type is known ([50a5226](https://github.com/casonadams/rho/commit/50a522689c165eee72a27c7dcb97dc4096f1aeae))
* **ui:** render links, underscores and strikethrough the same when streamed ([0e8a608](https://github.com/casonadams/rho/commit/0e8a6086c38e29ff1b1b912f1eea341b3c365c94))
* **ui:** replay full transcript on resize instead of duplicating replies ([45789cc](https://github.com/casonadams/rho/commit/45789cca650789723ff9e3517271a7513025b0dd))
* **ui:** resolve chunk-boundary italic markers like in-chunk ones ([e312f08](https://github.com/casonadams/rho/commit/e312f089e7eaa9ff1e3449c044f0f285de34f51a))
* **ui:** show steering messages in the transcript when the agent consumes them ([130e997](https://github.com/casonadams/rho/commit/130e997966970b476006f5f5abfb4ce3f09f7791))
* **ui:** size horizontal rules to the markdown render width ([506e04a](https://github.com/casonadams/rho/commit/506e04a4c23fc72a354c135f58237f739397aa3a))
* **workflow:** fail agent steps that stop early and hand runs off to the main agent ([1a58d08](https://github.com/casonadams/rho/commit/1a58d0864896dbab5ac8a66e45b4cf92722c8f93))


### Performance Improvements

* **engine:** resolve models and guard on the blocking pool ([eb3edea](https://github.com/casonadams/rho/commit/eb3edeaf282bf0c8d2926896f084752364f688d2))
* **engine:** reuse memoized token sizes when pruning loaded history ([deab91f](https://github.com/casonadams/rho/commit/deab91f29952310b44950a23d467017fc594399d))
* **fd:** count file lines only for rows that are emitted ([0dd89c9](https://github.com/casonadams/rho/commit/0dd89c9b9551b96401a5cd97e16b9a115fbb3d1d))
* **mcp:** serialize first connects per server instead of pool-wide ([7acde76](https://github.com/casonadams/rho/commit/7acde767fe2a475578a22d7b4522bd15cd2c6317))
* **provider:** stop rescanning buffered SSE bytes for line breaks ([40de0e6](https://github.com/casonadams/rho/commit/40de0e6e22871e0ba5d6f427c019338462df5a1d))
* **prune:** count history tokens once and skip copying unchanged history ([35a68d6](https://github.com/casonadams/rho/commit/35a68d6b16eb3a152c0374c5588352d16b262d1c))
* **read:** stop encoding image candidates once one fits the budget ([7c509fb](https://github.com/casonadams/rho/commit/7c509fb190d7ce743f51f1076819b03e4c3cb922))
* **rpc:** look up the git branch and hostname off the async runtime ([14eeb72](https://github.com/casonadams/rho/commit/14eeb72f613fc1b82ccc53543e4aa0c077eb0820))
* **session:** defer active-path rebuild during session replay ([6df9511](https://github.com/casonadams/rho/commit/6df9511eef2a6183dae3a4783bbe94441ec61387))
* **session:** skip rescanning persisted history for known secrets ([6ee4360](https://github.com/casonadams/rho/commit/6ee4360959de8f2c8e34d8b71772e47c3050bdb0))
* **session:** write forked history in a single durable append ([3b8f69f](https://github.com/casonadams/rho/commit/3b8f69f9618b89c070635cf761b5adcfee3f1736))
* **stream:** decode streamed write content incrementally ([d32389c](https://github.com/casonadams/rho/commit/d32389c6019993fffbf50c0939e049ad16349358))


### Code Refactoring

* simplify code base and harden permission, trust and session handling ([3e1d1ea](https://github.com/casonadams/rho/commit/3e1d1ea140df5d872ebaceefce68946d2b825529))

## [0.12.2](https://github.com/casonadams/rho/compare/v0.12.1...v0.12.2) (2026-10-29)


### Features

* **engine:** add static code quality completion gate via ripwire-rs ([726308a](https://github.com/casonadams/rho/commit/726308a2c79f63d941cdd844ced342d7e5761fc2))
* **engine:** increase quality gate retries to 3 with explicit attempt tracking ([daf2350](https://github.com/casonadams/rho/commit/daf23503930af853bb35b8c8baaddfc9d4e09a30))
* **models:** support haiku-5.5 model aliases and provider inference ([cddd74a](https://github.com/casonadams/rho/commit/cddd74ac281cd18d07862e9ec6264668a7b4729e))
* **runner:** event-driven background job waiting in ReAct loop with active spinner ([0852155](https://github.com/casonadams/rho/commit/085215591f41ff45347324184c1c95095d7eed66))
* **tools:** replace jobs polling with wait tool and idle auto-delivery ([ece9995](https://github.com/casonadams/rho/commit/ece9995848b1c07eb3ae29d1c0f583eec8a0a7ad))
* **tools:** support background bash jobs and inspection tool ([1d64fd4](https://github.com/casonadams/rho/commit/1d64fd4cdc760763c6ace8ace95907801daeb1fb))


### Bug Fixes

* **antigravity:** preserve thought signatures on streamed tool calls ([a847878](https://github.com/casonadams/rho/commit/a84787899018c51a7899813f187dd1c883012ad7))
* **antigravity:** use skip_thought_signature_validator and refactor engine harness ([2687eaf](https://github.com/casonadams/rho/commit/2687eafb2f9045f12ae8d3735f92c345cd8824d4))
* **engine:** load uncached workspace for completion quality gate ([74a53da](https://github.com/casonadams/rho/commit/74a53da384ceba7f9cc0c03b684f767316f095ae))
* **hooks:** wire lifecycle hooks and permission checks to agent turn runner ([126c450](https://github.com/casonadams/rho/commit/126c450c0deaeb1928ca89fc883b909ae436ff82))

## [0.12.1](https://github.com/casonadams/rho/compare/v0.12.0...v0.12.1) (2026-10-14)


### Features

* **config:** add role-based model routing presets and flags ([aea7851](https://github.com/casonadams/rho/commit/aea78510ab0fd9b5dadecb812fba6428f39df897))
* **engine:** add systemone decision provider and language server protocol tool ([151da1b](https://github.com/casonadams/rho/commit/151da1b74a7958ed273a546adfa9edb6232b352b))
* **engine:** add time-traveling stream rules and terminal session recording ([137f46b](https://github.com/casonadams/rho/commit/137f46b08ebf3a6643a93d9f48640ca9cc00def5))
* **engine:** preserve reasoning signatures and add react loop guidelines ([e0f1be1](https://github.com/casonadams/rho/commit/e0f1be12d47f78b96cc529e096444714b59c6518))
* **lsp:** implement native language server protocol tool and lifecycle manager ([e7e7f9b](https://github.com/casonadams/rho/commit/e7e7f9bc208cfb1c51095ec92be163ebaedbec1a))
* **mesh:** implement remote agent peer execution and cli workflows (rho agent) ([a718be0](https://github.com/casonadams/rho/commit/a718be08d48315e5530fdf3551959774aae55448))
* **mesh:** implement sovereign agent protocol, capability mesh, and agent tickets ([f6b0899](https://github.com/casonadams/rho/commit/f6b0899f1ab45a4ea3a82b303067e6c73da43ed2))
* **models:** add claude 5.5 series, mythos 5.1, and gpt-6.1-sol ([ea19947](https://github.com/casonadams/rho/commit/ea19947f4a3f15370643f5c21cf41f46a2642803))
* **models:** add dedicated models menu with judge precedence over guard ([15e3409](https://github.com/casonadams/rho/commit/15e3409f3007e27922b543c24130c4219ea1ca64))
* **models:** add gemini-4-argon models and upgrade merman to 0.9.0 ([9d2d08a](https://github.com/casonadams/rho/commit/9d2d08a1f47cd23bcedebc0394c7a989ff365102))
* **permission:** surface evaluator attribution in permission prompts ([e7c4ce6](https://github.com/casonadams/rho/commit/e7c4ce6632587aaacf181fdc9d89e387580dd694))
* **prompt:** steer model to prefer specialized MCP tools over bash ([090e75a](https://github.com/casonadams/rho/commit/090e75aa200dcda922fa969af23e70f61f87ac1c))
* **repl:** support inline ghost-text prediction and right-arrow acceptance ([091389e](https://github.com/casonadams/rho/commit/091389e4c1fc93b396c78255bf0bb2b97cf8751d))
* **repl:** support mid-prompt skill completion, range replacement, and directory chaining ([deb8c14](https://github.com/casonadams/rho/commit/deb8c14a830b0ea5009f8c899a55c1fb46c4b0a3))
* **routing:** add decision-model tier routing and route command ([e609886](https://github.com/casonadams/rho/commit/e6098868290039e5cbf6ec3dd9f4dd0958049f0f))
* **settings:** preserve modal stack and update model selections in-place ([5df6076](https://github.com/casonadams/rho/commit/5df607618622232bff3b25b836f8e7e9538b1c23))
* **subagent:** add budget awareness and recovery synthesis on exhaustion ([942176c](https://github.com/casonadams/rho/commit/942176c1619fd521c21e821b092bde4e09743f38))
* **subagent:** add subagent role definitions, args, and tool catalog declaration ([d949a06](https://github.com/casonadams/rho/commit/d949a0612dc6f94cb8367938844c4be9a406d050))
* **subagent:** implement isolated subagent execution loop and engine tool ([e9a26fc](https://github.com/casonadams/rho/commit/e9a26fc5ce2c1907fa14404cf84f2d1c0e387a60))
* **tools:** add universal virtual uri schemes to read tool ([19118b7](https://github.com/casonadams/rho/commit/19118b713b9c4dfb1e00ac6fe65f9df3012d1743))
* **tools:** implement hashline content-hashed patch editing mode ([50d2bc0](https://github.com/casonadams/rho/commit/50d2bc0f69dc66dcf845f56923a7387af3e6f96c))
* **tui:** expose role models and tool features in settings modal ([598125b](https://github.com/casonadams/rho/commit/598125bde774bc8ef0ac66896ccc16fd0693fdeb))
* **ui:** add ghost text rendering and acceptance in interactive editor ([124c908](https://github.com/casonadams/rho/commit/124c908cd34037915df28d41df8eedc79c92d13a))
* **ui:** track replacement range in AutocompleteItem and add set_text_with_cursor ([0b2f283](https://github.com/casonadams/rho/commit/0b2f2832442eec3e79bd72607697b42b87dfa81f))
* **vfs:** add universal schemes for diff, conflict, and pr context in read ([48d8a7f](https://github.com/casonadams/rho/commit/48d8a7f1e4ecb93f29bbe75c308c231269e87a53))


### Bug Fixes

* **antigravity:** preserve parallel tool calls and handle unsigned-first sentinel ([2feaa7e](https://github.com/casonadams/rho/commit/2feaa7e9dd664b18abc35582ddb6e7cc6fae4ab7))
* **engine:** preserve tool call thought signature in SSE stream to prevent loop ([529aa88](https://github.com/casonadams/rho/commit/529aa88b0148de96227791d49c1af1340d853018))
* **permission:** resolve merge conflicts and align settings modal tests ([454fdac](https://github.com/casonadams/rho/commit/454fdace52a985717f6318efd6b0be287eb7d7dd))
* **read:** reduce CRAP score on parse_gh_target and prevent gh cli network invocation in tests ([0d04463](https://github.com/casonadams/rho/commit/0d044632d02930eebd7f2d7c834183a944c2bb05))
* **skills:** load full skill content on first read without line limit ([9311e35](https://github.com/casonadams/rho/commit/9311e353bd4f463c7fa0badde2eedf350a5da60c))
* **subagent:** avoid panic on multibyte utf8 char boundary during tool result truncation ([3d40cc5](https://github.com/casonadams/rho/commit/3d40cc5b5d65099a94adf9d68856e7c73a5ccd9f))
* **subagent:** synthesize gathered findings on turn budget exhaustion instead of failing ([55311f7](https://github.com/casonadams/rho/commit/55311f7380e09674f96ea2dca8af9e56ad5e7bb0))


### Performance Improvements

* **session:** optimize JSONL session loading with zero-allocation line parser ([d6127db](https://github.com/casonadams/rho/commit/d6127db4c903631a26332508d5566f2891af5090))

## [0.12.0](https://github.com/casonadams/rho/compare/v0.11.0...v0.12.0) (2026-10-03)


### Features

* **adapter:** add bidirectional Rig anti-corruption layer message bridge ([877a1d6](https://github.com/casonadams/rho/commit/877a1d6f69d1bfe51dd102505fe10e59197141ff))
* **adapter:** decouple sessions, pruning, and providers via Rig anti-corruption layer ([8156d10](https://github.com/casonadams/rho/commit/8156d10234fe1826ab10e528e08a2fa4e3877ef0))
* **adapter:** map tool execution failures to typed Rig ToolErrorKind variants ([90d2488](https://github.com/casonadams/rho/commit/90d248878ae0662a3b9e2d84a26857fd8fe627c5))
* **engine:** migrate to rig 0.43.0 driver and lifecycle architecture ([d1e869a](https://github.com/casonadams/rho/commit/d1e869ab66e92bf7686c413730c3847bd6e3b8bd))
* **mcp:** modernize adapter with lazy lifecycle, idle reaper, disk cache, and definition trust ([0b53059](https://github.com/casonadams/rho/commit/0b530592b29811d3d78a8bfdf515ab1e1e05a5e2))
* **mcp:** support immediate deferred execution and deduplicate ui ansi parsing ([962c7a4](https://github.com/casonadams/rho/commit/962c7a4748dbd54c63a2297d0f93f4f4238f142d))
* **model:** add framework-independent chat message and tool domain types ([b673722](https://github.com/casonadams/rho/commit/b673722c042508855ab582f4a50926722ae27477))
* **permission:** add critical danger pre-flight intercept to guard evaluator ([202886c](https://github.com/casonadams/rho/commit/202886cae88bee035105a6e80254f4b28aec4785))


### Bug Fixes

* **antigravity:** format observation text with tool call signature ([fc98210](https://github.com/casonadams/rho/commit/fc98210578217dc2cf7ad5b23f8ddd3a133941c2))
* **antigravity:** pass clean response text for unsigned tool observations ([7f30cc7](https://github.com/casonadams/rho/commit/7f30cc7302ecb8e1b5dd8d4836d5f49e12f63482))
* **engine:** configure invalid tool call retry budget on agent runner ([cb5a2c6](https://github.com/casonadams/rho/commit/cb5a2c6c57b2fcded8b2fe0486f102fedf8adf7d))
* **engine:** strip canonical model prefix on wire calls and isolate provider extras ([d169a16](https://github.com/casonadams/rho/commit/d169a16d4ee945c03965c9cdefe1ad49b6eaa543))


### Performance Improvements

* **core:** optimize turn pruning and summary string sanitization ([bec9949](https://github.com/casonadams/rho/commit/bec994930c5e09d2c5607df7307b0e127d54e339))
* **presentation:** optimize kv string sanitization and early-break object formatting ([369b1ee](https://github.com/casonadams/rho/commit/369b1eee5cbe2e01c7b7e64434e5df75934dfa77))
* **tokens:** avoid parsing and cloning single-line json arguments in tool call estimation ([adc8ef0](https://github.com/casonadams/rho/commit/adc8ef076350d3dfbbb198de752f999b31285850))
* **ui:** avoid temporary string formatting allocations in render formatters ([f5861d2](https://github.com/casonadams/rho/commit/f5861d2c90917016f6329c3e104fe3b1dc0c4ff1))

## [0.11.0](https://github.com/casonadams/rho/compare/v0.10.1...v0.11.0) (2026-09-28)


### Features

* **cli:** support unified model spec in cli flags and env vars ([7205624](https://github.com/casonadams/rho/commit/7205624aa782ae1f5fff0fa6ad60e90793b4747a))
* **collab:** add interactive TUI and modal tool approvals for guest client ([66ec257](https://github.com/casonadams/rho/commit/66ec2573b62e97e84ec6586850aea1487465294e))
* **collab:** add slash commands, peer manager modal, and status indicators ([bdf8733](https://github.com/casonadams/rho/commit/bdf87333a555533ba40741aca2aefdd9a3a4c668))
* **collab:** exchange hostname in handshake and track peer identity ([1d5af53](https://github.com/casonadams/rho/commit/1d5af5320c4cb6977fd623249492df6ae3570ae9))
* **collab:** implement guest client for rho join ([c4a6fef](https://github.com/casonadams/rho/commit/c4a6fef4622a7375eb9a385734a55560705282d3))
* **collab:** implement host collab server and peer multiplexing ([dc7182b](https://github.com/casonadams/rho/commit/dc7182b9c05d4fe02b94b3e3f39d49501637db99))
* **collab:** implement wire protocol and cryptographic handshake ([1d4b0f3](https://github.com/casonadams/rho/commit/1d4b0f3fc964c9722d504fe9738107ae0fc5ff70))
* **collab:** synchronize footer metrics and session activity to peers ([0265f0d](https://github.com/casonadams/rho/commit/0265f0db71b2178b02eca96f11d22e4e95227f89))
* **collab:** synchronize prompt and turn start across peers ([c3308b6](https://github.com/casonadams/rho/commit/c3308b62541b3ea8379be34b8aace014d6e9407c))
* **collab:** synchronize shared tool approvals and multiplex host events ([2ec3b8b](https://github.com/casonadams/rho/commit/2ec3b8b62eb3c5868896ed76cd13832f74dd90c6))
* **collab:** wire /collab command autocomplete and initial snapshot hydration ([3c53231](https://github.com/casonadams/rho/commit/3c53231c5cd38c6fa7628d677ec36aeb49b29f40))
* **compaction:** sanitize large command scripts and tool aliases in serialization ([3678dd9](https://github.com/casonadams/rho/commit/3678dd9e493b1991f45e410efd19504dec1289bd))
* **config:** add legacy model config migration and canonical model spec ([78f6813](https://github.com/casonadams/rho/commit/78f6813db382cf53c788b86afc36fceabd0519f7))
* **config:** introduce ModelsConfig role table and enforce serialization hygiene ([7ee71ca](https://github.com/casonadams/rho/commit/7ee71ca7a83b4f5cfc07c234390efc0484e2c253))
* **context:** implement cache-aware pruning, artifact spilling, and speculative compaction ([5815f3e](https://github.com/casonadams/rho/commit/5815f3e822502a7459fbc10c71e209e2f7a875ae))
* **context:** make historical tool pruning adaptive to model context window ([16144ec](https://github.com/casonadams/rho/commit/16144ec27b0d62932e6a19ea7e59ee023cbaaa25))
* **context:** wire active model to historical tool pruning and dynamic read padding ([0bc0afc](https://github.com/casonadams/rho/commit/0bc0afc539b6695a00eb1489fe544c26c2f01d51))
* **context:** wire default artifact demotion hook and document optimization spec/plan ([b6dc1f2](https://github.com/casonadams/rho/commit/b6dc1f2b4b0b4d9aa53f61abf09c2b63b46aa1e3))
* **engine:** prune historical failed bash commands outside protection window ([c9284cc](https://github.com/casonadams/rho/commit/c9284cc97093074b3d6c52bde2dcce88e707cadb))
* **engine:** run speculative auto-compaction asynchronously in background ([8f74a9e](https://github.com/casonadams/rho/commit/8f74a9ef61894fd77b2a143e5efa2d7ebcc1bc53))
* **model:** implement model spec parser and guard non-thinking invariant ([7d097a3](https://github.com/casonadams/rho/commit/7d097a381e554ad05e5af44029e5469ae17c4520))
* **permission:** add critical danger regex and guard system prompt ([3c0f472](https://github.com/casonadams/rho/commit/3c0f472c2fb740e4325448572b97b12fa1f33929))
* **permission:** add guard evaluator and structured verdict parser ([ff4fecf](https://github.com/casonadams/rho/commit/ff4fecf26c31ec0592ef13308cb2606069adafeb))
* **permission:** align guard prompt with skill builder xml and generic security boundaries ([2829371](https://github.com/casonadams/rho/commit/2829371db44c7601d23e0412d222f49250438dfa))
* **permission:** integrate guard model evaluator into permission hook ([64b79ca](https://github.com/casonadams/rho/commit/64b79cad63f42b9b0ad88fdff1d19299d749f196))
* **permission:** refine prompt notice order, 10s timeout, and built-in baselines ([a03f83a](https://github.com/casonadams/rho/commit/a03f83ab3bcc8c5fe530e9befb87dcf5c3c5b8d2))
* **repl:** support canonical model spec in engine factory and repl model selector ([d72c537](https://github.com/casonadams/rho/commit/d72c53789bc4ee7073a5b8db195af0f3d4b80e65))
* **settings:** add guard model configuration and selector ([0818dee](https://github.com/casonadams/rho/commit/0818deeabb6e8c55fcde8d4a65aa7a81bc36fe38))
* **tokens:** calibrate text token estimation for claude models ([c876518](https://github.com/casonadams/rho/commit/c87651887831bc12719fb46623f5e1fb676c95ae))
* **tools:** collapse repeated lines and window clean bash outputs ([a9f980c](https://github.com/casonadams/rho/commit/a9f980c8c54ce9f8405a95492d7f8572d1d7e253))
* **tools:** delegate external and protected path gating to permission hook ([3968f20](https://github.com/casonadams/rho/commit/3968f20611c6f0faa5c363e1aa52dec5798223dc))
* **tools:** group rg matches by file and reduce search limits ([87fbb00](https://github.com/casonadams/rho/commit/87fbb0045759e46f8d1fbab425aa45f6742a26af))
* **tools:** spill truncated read, rg, and fd outputs to artifact files ([116a59e](https://github.com/casonadams/rho/commit/116a59ef7b92ecf8ca47d2a1f597ed00ab890432))


### Bug Fixes

* **compaction:** preserve cache prefix and turn boundary during mid-run compaction ([eee0ddd](https://github.com/casonadams/rho/commit/eee0ddd967952963415c2f217174245dba336384))


### Performance Improvements

* **test:** accelerate test suite and coverage execution with nextest ([374aaef](https://github.com/casonadams/rho/commit/374aaef73db82b15471b3d498d92b19a61d675e5))


### Miscellaneous Chores

* **release:** trigger 0.11.0 release ([3a1eb2e](https://github.com/casonadams/rho/commit/3a1eb2ece69df2c1513068c5d338cfed42954504))

## [0.10.1](https://github.com/casonadams/rho/compare/v0.10.0...v0.10.1) (2026-09-25)


### Features

* **crap:** metric ([#50](https://github.com/casonadams/rho/issues/50)) ([f085381](https://github.com/casonadams/rho/commit/f08538110474d1b56a50c28c83f981d122c1c7dd))
* **exa:** gemini search ([#51](https://github.com/casonadams/rho/issues/51)) ([f01bcc2](https://github.com/casonadams/rho/commit/f01bcc24fa4f6d608d4d666b9812c0d9c9226be0))
* **hooks:** add rtk token optimization hook example and docs ([#44](https://github.com/casonadams/rho/issues/44)) ([c539852](https://github.com/casonadams/rho/commit/c53985211f72a296c1f8ebc141f2cd88a2a5bef7))
* multimodal analysis ([#53](https://github.com/casonadams/rho/issues/53)) ([cb27138](https://github.com/casonadams/rho/commit/cb2713835c97ec5bfa160899aef5eb0ce8137f56))
* **tools:** add web tool toggles, search engine selector, and settin… ([#49](https://github.com/casonadams/rho/issues/49)) ([519fc6f](https://github.com/casonadams/rho/commit/519fc6fdaab722eaafa3c229e9cb7c9c6e9b4886))
* **web:** add specialized fetch extractors for GitHub and YouTube ([#52](https://github.com/casonadams/rho/issues/52)) ([fd907bc](https://github.com/casonadams/rho/commit/fd907bcf1c812ad32200719b92f61325d8228013))


### Bug Fixes

* **antigravity:** restore daily endpoint priority and non-blocking metadat a failover ([#48](https://github.com/casonadams/rho/issues/48)) ([a60127f](https://github.com/casonadams/rho/commit/a60127f936a2db7306c4c497430838201c73e796))
* **ci:** pages deployment fix remove wasm ([6b3ee3a](https://github.com/casonadams/rho/commit/6b3ee3af6af9f8d80e1144ee46042bf2e05a2ace))

## [0.10.0](https://github.com/casonadams/rho/compare/v0.9.0...v0.10.0) (2026-09-22)


### ⚠ BREAKING CHANGES

* **prompts:** Prompt templates in .rho/prompts/ are no longer discovered. Move prompt templates to .agents/prompts/ or prompts/.
* **mcp:** Project MCP configs in .rho/mcp.json are no longer loaded. Move project MCP configs to .agents/mcp.json or .mcp.json.

### Features

* **mcp:** resolve project mcp config from .agents/mcp.json instead of .rho/mcp.json ([f495775](https://github.com/casonadams/rho/commit/f495775de2d0c760958fcc8f5268d0bbf0ed4abb))
* **permission:** support rtk command wrapper in bash analysis and read-only evaluation ([50a1704](https://github.com/casonadams/rho/commit/50a170445916e71428037832ecd32df9c1802976))
* **prompts:** resolve prompt templates from .agents/prompts instead of .rho/prompts ([118711a](https://github.com/casonadams/rho/commit/118711a6e8d730ba148cbb6902d83c5ac0cb6a7c))


### Bug Fixes

* **engine:** do not prune assistant tool-call arguments during context replay ([de3d7aa](https://github.com/casonadams/rho/commit/de3d7aa97059fef853526bfd651f0db686ace185))

## [0.9.0](https://github.com/casonadams/rho/compare/v0.8.3...v0.9.0) (2026-09-21)


### ⚠ BREAKING CHANGES

* **hooks:** Lifecycle hooks in .rho/hooks/ are no longer discovered. Move lifecycle hooks to .agents/hooks/.

### Features

* **engine:** add transient network error retry across all providers ([f0a3cc5](https://github.com/casonadams/rho/commit/f0a3cc5d6488693f4018e8336f66d9d8b8de2077))
* **hooks:** resolve lifecycle hooks from .agents/hooks instead of .rho/hooks ([57bce7d](https://github.com/casonadams/rho/commit/57bce7d637e16b07730d636c6f2a50fb97201830))


### Bug Fixes

* **engine:** add antigravity transport error failover and production endpoint priority ([f1eb2c7](https://github.com/casonadams/rho/commit/f1eb2c76f328ce6894520026397148cfcdf328bc))

## [0.8.3](https://github.com/casonadams/rho/compare/v0.8.2...v0.8.3) (2026-09-20)


### Features

* **auth:** support non-tty and key-stdin login for scriptability ([0d25210](https://github.com/casonadams/rho/commit/0d25210729b3b1576ce09224b36b70bbc69d4464))
* **build:** add windows icon resource and synchronize config docs ([d403179](https://github.com/casonadams/rho/commit/d403179aa0640779f0eca0461a72d77721de249a))
* **cli:** wire models subcommand to model store and dynamic discovery ([f520128](https://github.com/casonadams/rho/commit/f5201282f6b9bf57ee70c6d383fcf47177215923))
* **config:** support per-provider models table and switch resolution ([f494a46](https://github.com/casonadams/rho/commit/f494a46d9a66a205561fdc9f7c87c6fb756c3644))
* **repl:** make skill discovery, line editor init, and clipboard pasting non-blocking ([3aed51a](https://github.com/casonadams/rho/commit/3aed51a81c89d6dcf096c898a4db2956825a7954))


### Bug Fixes

* **auth:** strip BOM and fail closed on auth file parse errors ([293a67c](https://github.com/casonadams/rho/commit/293a67c7bc6420e39e16b3927ddbf13a15d208e9))

## [0.8.2](https://github.com/casonadams/rho/compare/v0.8.1...v0.8.2) (2026-09-20)


### Features

* **quota:** add cache invalidation and 30-second cooldown to QuotaTracker ([cc898f7](https://github.com/casonadams/rho/commit/cc898f7c0cdaceeafdc62595eca3608f0f0178ee))
* **quota:** refresh quota on turn completion and periodically during active turns ([736ef09](https://github.com/casonadams/rho/commit/736ef09f8a6125a8c34a36034e36402a02043948))
* **tokens:** account for image tool results in token estimation and memo hashing ([fa20189](https://github.com/casonadams/rho/commit/fa201892d52631ee627d2d62baf287f251963fa9))
* **tokens:** add model-aware BPE dispatch and image token accounting ([588a284](https://github.com/casonadams/rho/commit/588a2842f1e3594898cea3f48e04eebe473f9e19))
* **tokens:** fix compaction accounting, capture summarization cost, and reconcile anchors ([5ef0371](https://github.com/casonadams/rho/commit/5ef037148a1cca7a1f8e2b1d8b1444f11243b96c))
* **tokens:** optimize message hashing and enforce bounded cache capacity ([ffb12e5](https://github.com/casonadams/rho/commit/ffb12e5ed92c61a2aa1d6132026f01b926a02da0))
* **tokens:** prune tool result image blocks from historical conversation context ([7f268f4](https://github.com/casonadams/rho/commit/7f268f4227c4c008f1588d578ea13322d375e07f))
* **ui:** default to native hardware cursor with configurable software fallback ([3381378](https://github.com/casonadams/rho/commit/338137844d5a4c68b8060cba2841fa6a67c6b8db))


### Bug Fixes

* **engine:** allow starting session without network connection ([7a09437](https://github.com/casonadams/rho/commit/7a094374db0e3da8a78d11a3fe97a0e7bccf4e1e))
* **quota:** remove periodic quota polling during idle in REPL and RPC daemon ([bdb4530](https://github.com/casonadams/rho/commit/bdb453062a8fbd1b4c07ed9f9087e4e65c4974a9))
* **quota:** update quotas in real time during idle and turns ([9664527](https://github.com/casonadams/rho/commit/9664527237db3bc7bbfd751fb46bfca61bfb62e8))

## [0.8.1](https://github.com/casonadams/rho/compare/v0.8.0...v0.8.1) (2026-09-19)


### Features

* **compaction:** prune transcript tool results and retry on context overflow ([4e39143](https://github.com/casonadams/rho/commit/4e391434fdbe83e232935b7b17e81ad3709c3ecd))
* **engine:** decouple volatile git status from static system prompt cache prefix ([a45ffe0](https://github.com/casonadams/rho/commit/a45ffe0d5015e29ba439b08d1f5d4ac5c5967393))
* **engine:** extend historical replay pruning to web, edit, and mcp tools ([20723bd](https://github.com/casonadams/rho/commit/20723bd15e393b532a6c42b83480b857c809e780))
* **engine:** implement 4-breakpoint prompt caching and deterministic tool sorting ([a9d49b4](https://github.com/casonadams/rho/commit/a9d49b40d36b31fae9965dcf683d2941fa6bf39c))
* **engine:** prune historical read, search, and write replay payloads ([69a26ab](https://github.com/casonadams/rho/commit/69a26abd7f8b6e2380783a82fa67228649e8914f))
* **mcp:** implement deferred tool search and dynamic tool activation ([df758b1](https://github.com/casonadams/rho/commit/df758b1ae9d08238b07c959ebd95bce1cd75851c))
* **metrics:** compute and display prompt cache efficiency and hit ratio ([d7f968d](https://github.com/casonadams/rho/commit/d7f968d3c989de67aa13e76ab33438c0c5055b4a))
* **repl:** display prompt cache hit ratio in session diagnostics ([244006c](https://github.com/casonadams/rho/commit/244006c3c81c8b1c80f7a7b3744af13a084388cc))
* **skills:** discover project skills from .agents/skills instead of .rho/skills ([2ad122f](https://github.com/casonadams/rho/commit/2ad122f65b8bd2bdbaa1b7b6e93cc567bd7586bd))
* **tokens:** memoize message token counting and compact tool call arguments ([4dce985](https://github.com/casonadams/rho/commit/4dce9855c9bcb63c746cad6a9d2948be4df1c49c))


### Bug Fixes

* **engine:** disarm spinner instead of clearing on approval start ([048536d](https://github.com/casonadams/rho/commit/048536d9d511bdea582a59b3d97afdb27498e1a8))
* **repl:** flush UI batch immediately on flushing turn events ([bfd3797](https://github.com/casonadams/rho/commit/bfd3797ffe37fcffef40f076f4e6ef6cb182d8b6))
* **repl:** prevent input lockups during tool runs and block streaming ([c2098db](https://github.com/casonadams/rho/commit/c2098db09491905f16710a7b33fba6b67c7d3d46))
* **ui:** wrap long words without exceeding block width or dropping spaces ([711fe1a](https://github.com/casonadams/rho/commit/711fe1abe7620d5601b1144137d15ce800612b39))


### Performance Improvements

* **repl:** guard ui channel select loops and offload image processing ([1ab61dd](https://github.com/casonadams/rho/commit/1ab61dddb1caa9dfa5fcd2951f97eb6812c9970e))
* **tui:** atomicize transcript card write and eliminate multi-pass repaints ([16fa133](https://github.com/casonadams/rho/commit/16fa133af89da48a1b4e4fa260790d756dbd5b97))
* **ui:** lazily read file at most once across edits in diff cards ([819c6e0](https://github.com/casonadams/rho/commit/819c6e0aeef46e5629a541d6d8b306bdd17e708f))
* **ui:** pre-warm syntax highlighter on background thread at startup ([ee347eb](https://github.com/casonadams/rho/commit/ee347eb453a1817da3f5d2a4431fcd00d5a178ac))

## [0.8.0](https://github.com/casonadams/rho/compare/v0.7.5...v0.8.0) (2026-09-18)


### Features

* **compaction:** add CompactionSummaryPayload schema and renderer ([cf95d6b](https://github.com/casonadams/rho/commit/cf95d6bf979e441d290a8ea56ce9b0841683a23b))
* **compactor:** integrate DemotionHook for context eviction ([e3d3a92](https://github.com/casonadams/rho/commit/e3d3a92066687b08affbaaca8c778bcbac13efe7))
* **compactor:** structured summary extraction with multi-stage fallback ([0ba9851](https://github.com/casonadams/rho/commit/0ba98512e1ccd1eee351bbb35e9baf3d651a1cbe))
* **engine:** adopt rig 0.42 model listing, 429 retries, and hook scratchpads ([de7afcf](https://github.com/casonadams/rho/commit/de7afcfc73ccb66ae878573d1afab99c87680a7b))
* **engine:** adopt rig 0.42 truncation recovery, invalid tool healing, and tool simplification ([a9ab82b](https://github.com/casonadams/rho/commit/a9ab82bb1a0875168d81076c0e85e4cdc1c48d42))
* **engine:** implement local embeddings, passive RAG, and settings toggle ([a37e577](https://github.com/casonadams/rho/commit/a37e577aa68b862f19f7fd260dd9f3f389361523))
* **engine:** prune verbose historical bash outputs across turns ([fa7fbc6](https://github.com/casonadams/rho/commit/fa7fbc6a1e639b7064cd02137d1e3ffe07729578))
* **tokens:** implement rig TokenCounter for BpeTokenCounter ([4e8d672](https://github.com/casonadams/rho/commit/4e8d67204dca1b6076b200733c9d5fd3a3cd0510))


### Bug Fixes

* **antigravity:** align thinking budget and model enum wire protocol with pi-antigravity ([47542b1](https://github.com/casonadams/rho/commit/47542b1ce62c1f2aa8b66339b13bf940bc2935ef))
* **build:** allow linker_messages to suppress macOS eh_frame warning ([dd30e54](https://github.com/casonadams/rho/commit/dd30e5455819b6b55870d01367e71b83b6c782c1))
* **chatgpt:** track reasoning part coordinates across output items in sse parser ([3d2477f](https://github.com/casonadams/rho/commit/3d2477fbbf8967fc002af43f095faeb77ff46dd7))
* **provider:** restore ollama real context discovery and power-of-two formatting ([a75c6b8](https://github.com/casonadams/rho/commit/a75c6b8e8a4a4007950b9336ef02d167bb5281e8))
* **quota:** refresh quota synchronously on model switch and retry with token refresh ([3617932](https://github.com/casonadams/rho/commit/36179329425937beb84856dec60aeaea6dc28407))
* **ui:** eliminate jumpiness, blocking redraws, and spinner starvation ([0d2e075](https://github.com/casonadams/rho/commit/0d2e075315ee7075689c96355f26f6ae9ecd82e6))


### Performance Improvements

* **build:** feature-gate fastembed and tune release codegen to reduce binary bloat ([30cc80d](https://github.com/casonadams/rho/commit/30cc80d05cc2d50ffe6b26336079186650daffcc))
* **build:** optimize compile profiles and consolidate integration test binaries ([52b4b74](https://github.com/casonadams/rho/commit/52b4b748d660018fda6b377f2193436d158c4a39))

## [0.7.5](https://github.com/casonadams/rho/compare/v0.7.4...v0.7.5) (2026-09-14)


### Features

* **ui:** support configurable hardware and software cursor modes ([c4a4fd5](https://github.com/casonadams/rho/commit/c4a4fd593f71180d3ce190176398a50b96976720))


### Bug Fixes

* **antigravity:** cap gemini max output tokens at 65535 and extract field violations ([eb72e59](https://github.com/casonadams/rho/commit/eb72e59214d03cbed610ee7b1166513a9a210389))
* **antigravity:** use thinkingLevel instead of thinkingBudget for gemini-3.5-flash-lite ([3a3c7ab](https://github.com/casonadams/rho/commit/3a3c7abf0ea2c032573b20d7fbcdc1eaacb1cdcd))
* **chatgpt:** inject paragraph breaks between reasoning summary parts and unify sse streaming ([a971518](https://github.com/casonadams/rho/commit/a971518cb4432ba0e5841eb9ed7e04226a9c4d27))
* **chatgpt:** set store to false and request encrypted reasoning in codex requests ([9f5247f](https://github.com/casonadams/rho/commit/9f5247f3ad5746563630e4c248328b8b4e7d0fdc))
* **claude:** track prompt cache tokens and fix request cache breakpoints ([96a6d34](https://github.com/casonadams/rho/commit/96a6d34942909b1be88353b2d1ba8b8711a73cc7))
* **engine:** normalize cached prompt tokens and anchor in-flight context estimation ([328311a](https://github.com/casonadams/rho/commit/328311af360da522c63ca5aa137727fbc769fa50))
* **release:** align rho-wasm workspace version ([5206eb8](https://github.com/casonadams/rho/commit/5206eb8e86763c2a9207f6246d2db389b15eabed))
* **ui:** sanitize carriage returns in tool output and block rendering ([43f8d18](https://github.com/casonadams/rho/commit/43f8d1805360065a557b7d15422edf440662db49))
* **ui:** strip carriage returns in streaming thinking and verify natural line breaks ([232396a](https://github.com/casonadams/rho/commit/232396a70f722f52278f9cbd0589a23862ef431f))


### Performance Improvements

* **build:** enable fat lto and single codegen unit for release profile ([f6b50cc](https://github.com/casonadams/rho/commit/f6b50ccec3b752fe59fe569fa09b67c311d90479))

## [0.7.4](https://github.com/casonadams/rho/compare/v0.7.3...v0.7.4) (2026-09-14)


### Features

* **remote:** enable in-browser iroh p2p relay for web hub ([4756f5b](https://github.com/casonadams/rho/commit/4756f5b1e01a7f6dfe0e03d37fc879416f46f418))


### Bug Fixes

* **hub:** bust wasm cache and preserve sessions dir across remote connections ([12aa467](https://github.com/casonadams/rho/commit/12aa467aadc73142de5f44b94ad95378db82c551))
* **wasm:** retain iroh endpoint in irohpeer and handle client disconnects ([bf8ae2b](https://github.com/casonadams/rho/commit/bf8ae2b0bfb9ab5202dd3a1262d0624b21ba8f5c))

## [0.7.3](https://github.com/casonadams/rho/compare/v0.7.2...v0.7.3) (2026-09-14)


### Features

* **config:** enable mcp by default and merge server configuration ([7cf66f7](https://github.com/casonadams/rho/commit/7cf66f7328e9680554ddfa682f64206001a9ac45))
* **hub:** add static pwa fleet dashboard and website docs integration ([1e9f5b4](https://github.com/casonadams/rho/commit/1e9f5b47572c86dc6cf47b562bcf5b93d8a1ac0b))
* **hub:** broadcast turn start events and display tool activity in session view ([98b4dd4](https://github.com/casonadams/rho/commit/98b4dd4b9438e814bfa1af47f070e2c08f17cf85))
* **hub:** enhance steering responsiveness, input morphing, and live turn reflection ([2df3036](https://github.com/casonadams/rho/commit/2df3036a986430081be8be8dab540f8f834f58d1))
* **hub:** link active session in /remote pairing url and auto-hydrate on connect ([a2d6655](https://github.com/casonadams/rho/commit/a2d665517009e855cffaa499b63fe0a6326d00ef))
* **hub:** move working indicator to input divider and align tool calls with TUI ([7eff79d](https://github.com/casonadams/rho/commit/7eff79d52363902484e634502561d3d0dd2b6c73))
* **hub:** populate conversation history on session switch and initial load ([fc1895b](https://github.com/casonadams/rho/commit/fc1895b79569e2e9390aab4e23e6215d97bc4960))
* **hub:** single-line prompt input by default with auto-growing multiline support ([981920d](https://github.com/casonadams/rho/commit/981920d96732da8591b41948b2ad1f1004c0a753))
* **hub:** style tool cards and handle tool event streaming in session view ([97e9f27](https://github.com/casonadams/rho/commit/97e9f27814994f3647e23dfbbf5cf2b1cc737ddc))
* **hub:** sync live footer usage per step and bidirectional approval dismissal ([45976a7](https://github.com/casonadams/rho/commit/45976a7ead0d23065713ead2e40395fb09087408))
* **remote:** broadcast TurnEnd and StatusChanged events on turn completion and cancellation ([6774dc0](https://github.com/casonadams/rho/commit/6774dc02ea7ac3dfbc9373eef9805a76bc3ca7e4))
* **remote:** support bidirectional prompt injection, first-wins tool approvals, and styled permission cards ([7234ca8](https://github.com/casonadams/rho/commit/7234ca894056ff590741d53cbefe47bf17bd6644))
* **remote:** track remote active state and peer counts in footer state ([a626e22](https://github.com/casonadams/rho/commit/a626e221b8ad46b90dae4c7413b83069386dae77))
* **render:** add BroadcastPresenter to mirror turn streaming to remote peers ([b2384aa](https://github.com/casonadams/rho/commit/b2384aacac5d1f158e75111538da0fda1528d829))
* **repl:** add /remote command and interactive pairing modal ([856351e](https://github.com/casonadams/rho/commit/856351e90188c383d59dc9e110ad6eb73d89929e))
* **rpc:** add node info, create session, and remote auth bridge commands ([2e43cc7](https://github.com/casonadams/rho/commit/2e43cc78ee6136f50f38a597ff79839f04e5b49b))
* **serve:** add native iroh endpoint daemon and serve subcommand ([bc0937d](https://github.com/casonadams/rho/commit/bc0937ddebe9c0b055e5f9a364e5c7ae72662020))
* **serve:** add websocket bridge to remote server for direct browser pairing ([33a5fd6](https://github.com/casonadams/rho/commit/33a5fd6b31ab7f6a4a8c6adba26c84daddfc2d02))
* **tui:** render clean remote state and peer count indicator on top divider ([27cbe7e](https://github.com/casonadams/rho/commit/27cbe7e9e409182ac624ef5499893d9326d17c06))
* **ui:** display configured mcp servers in welcome banner ([c1ce031](https://github.com/casonadams/rho/commit/c1ce0313fea62140b700375202b2067e95b212af))
* **ui:** format mcp server and tool call in execution summaries ([dd4a5a5](https://github.com/casonadams/rho/commit/dd4a5a5ebb6c571444c3c3c770c25ff747c39dda))
* **wasm:** add rho-wasm webassembly client package and build target ([42cd29b](https://github.com/casonadams/rho/commit/42cd29bfb0cda9169eebd6a29d6b0b33f4b42ef4))


### Bug Fixes

* **hub:** add auto-scroll during streaming, format markdown, and fix session labels ([db66fa2](https://github.com/casonadams/rho/commit/db66fa2e536c56efd2d3c8dc88d118446f2c62d4))
* **hub:** fix independent chat scrolling, pin input bar, add working indicators, and make sidebar collapsible ([9f33f38](https://github.com/casonadams/rho/commit/9f33f38cddd05182cc66bc21a25f80e9c7f63d99))
* **hub:** hide session UI components in workspace view ([75d6c01](https://github.com/casonadams/rho/commit/75d6c010b469a5a292df5fd1eda5fcd175dee6f0))
* **hub:** parse tickets cleanly from pairing URLs with query parameters ([a38ea6c](https://github.com/casonadams/rho/commit/a38ea6c5c0ecc178415f0bba9ccf39f020c47e0b))
* **hub:** prevent tool cards and chat bubbles from collapsing via flex-shrink ([556a9f8](https://github.com/casonadams/rho/commit/556a9f8cd32f2fed061e1dbe8b5a27ecf92053e1))
* **hub:** use native JSON parsing for RPC frames and handle blob stream messages ([f3f8737](https://github.com/casonadams/rho/commit/f3f8737cb3fa112de5779d1c1e25dd8b46228bb7))

## [0.7.2](https://github.com/casonadams/rho/compare/v0.7.1...v0.7.2) (2026-09-12)


### Features

* **www:** introduce pirho wordplay and pi.dev heritage across site ([4886b57](https://github.com/casonadams/rho/commit/4886b578edf5ef87889d18a393e58a434f8ad8df))

## [0.7.1](https://github.com/casonadams/rho/compare/v0.7.0...v0.7.1) (2026-09-12)


### Features

* **ui:** render comprehensive Mermaid diagrams via headless merman ASCII engine ([f71e9f2](https://github.com/casonadams/rho/commit/f71e9f251539d09cf24aed918c126a5d74ef944f))
* **ui:** wrap live streaming markdown agent output on word boundaries ([ed888c6](https://github.com/casonadams/rho/commit/ed888c6a4a86791e5dc0aa3127a253ec287f130c))
* **ui:** wrap live streaming thinking output on word boundaries ([6658972](https://github.com/casonadams/rho/commit/6658972008afc85d27b61f5be9deb71ed63ae676))
* **ui:** wrap live streaming thinking output on word boundaries ([4e59aa6](https://github.com/casonadams/rho/commit/4e59aa6c5ef545c31532a6a77184497b76b1ed26))
* **ui:** wrap markdown agent output and thinking on word boundaries ([ac31001](https://github.com/casonadams/rho/commit/ac31001e4965f3881596091e1eb9d74eb51f64af))


### Bug Fixes

* **ui:** ensure tool cards break to fresh line after streaming thinking ([f4d3348](https://github.com/casonadams/rho/commit/f4d33481c858091ad917369b8da7603b0c4cba56))

## [0.7.0](https://github.com/casonadams/rho/compare/v0.6.2...v0.7.0) (2026-09-12)


### Features

* **claude:** add claude-fable-5.1 preset and alias with 1M context ([c8ade12](https://github.com/casonadams/rho/commit/c8ade12aa8ea760471959f126168f83725feb042))
* **claude:** add oauth rate limit and usage quota tracking ([b9bf293](https://github.com/casonadams/rho/commit/b9bf29314720ce5ab3c356481cf2471531fba1c8))
* **claude:** update model presets to include latest Claude models ([56c36b4](https://github.com/casonadams/rho/commit/56c36b406375081ddc33282ad3da9d17076320d3))
* **mcp:** enhance MCP support with streamable HTTP, OAuth 2.1, .mcp.json, and TUI modal ([65e07ee](https://github.com/casonadams/rho/commit/65e07ee0565feaeb32c3407f292bc61f47986014))
* **repl:** expand /settings modal and add interactive /help modal ([48e3b75](https://github.com/casonadams/rho/commit/48e3b755a9348a77d6e25ee2dcfe9a1d209c26f2))
* **tokens:** recognize 1M context windows for sonnet, opus, and fable models ([e47b4df](https://github.com/casonadams/rho/commit/e47b4df74ac37bf3d52abf3ade7f5e8875f26410))
* **tools:** add script tool for sequential batching with regex output filtering ([310a25c](https://github.com/casonadams/rho/commit/310a25c91e91efaba127bed9b74d194cfc9858b5))
* **ui:** add 1-space horizontal padding to block outputs, spinners, and thinking ([dfec297](https://github.com/casonadams/rho/commit/dfec297479f6db2e1ee91ca27a20f7c7856efe95))
* **ui:** add barycenter crossing reduction and dynamic branch label spacing ([361867d](https://github.com/casonadams/rho/commit/361867d05ae6bfcbe8517fb4dafa6a0e4e75a253))
* **ui:** add configurable outline border style for blocks and cards ([635c31b](https://github.com/casonadams/rho/commit/635c31b4088374de40e9ade2dc473f90b1d0f02b))
* **ui:** add native terminal flowchart renderer with collision-free loop routing ([1fbf5b3](https://github.com/casonadams/rho/commit/1fbf5b32f2f0fb9ee23f9667ef5395e538323798))
* **ui:** default block style to border and user messages to blue ([7dfa038](https://github.com/casonadams/rho/commit/7dfa0383cf87756362d7b8da0933e229d0a930c6))
* **ui:** default border styles to grey/dim palette ([f3d332e](https://github.com/casonadams/rho/commit/f3d332eba788a1fbd1f3d75c6e7434e562b93767))
* **ui:** implement flicker-free software block cursor ([75d2275](https://github.com/casonadams/rho/commit/75d2275c44f835a42e360f53736c5ec1601bc946))
* **ui:** preserve word boundaries when wrapping styled blocks, tables, and layouts ([73f0ebc](https://github.com/casonadams/rho/commit/73f0ebcd9327bee53bb654156af2aa8e51df4546))
* **ui:** standardize line number gutter across read, edit, and write ([c2f7b9e](https://github.com/casonadams/rho/commit/c2f7b9e6ba978a4b5511b4a7b90d0eee6ca09f47))
* **ui:** support multiline labels and collision-free edge label spacing in flowchart renderer ([1ab4ebc](https://github.com/casonadams/rho/commit/1ab4ebca0930d4ba5b5dc848744a69db78af6bf3))
* **ui:** suppress software cursor on terminal focus loss ([4902f7c](https://github.com/casonadams/rho/commit/4902f7c1667d7782f7def3520d2e804bdccd4a9c))
* **ui:** toggle block style with ctrl+s and autosave to config ([fb6e03a](https://github.com/casonadams/rho/commit/fb6e03aaf00f0bc1b038291a1d06fbe791338560))
* **ui:** unify streaming render, transcript commitment, and in-flight resize reflow ([af0fe9c](https://github.com/casonadams/rho/commit/af0fe9c358b009e702843582e68ed8c517b01b42))


### Bug Fixes

* **bash:** eliminate race condition in process group cancellation test ([ee21a0f](https://github.com/casonadams/rho/commit/ee21a0fc2bf36749d63b38d15848f112528487f5))
* **bash:** sanitize ansi escapes split across chunk boundaries ([2ec76c1](https://github.com/casonadams/rho/commit/2ec76c1e1d0a8bc2d7de9900fe9d34607f648062))
* **claude:** align request payload and headers with Claude Code subscription requirements ([ea7f848](https://github.com/casonadams/rho/commit/ea7f84835c1788e2cf92c4bf0ff2b750fb7c9249))
* **claude:** fix oauth flow and map tools for subscription use ([6df5697](https://github.com/casonadams/rho/commit/6df56979e8d14f49255232122bbdb972ba4a454a))
* **markdown:** render mermaid blocks without fences and fix flush order ([88910ae](https://github.com/casonadams/rho/commit/88910ae69c701fad050100f842b6a7e2a6fee766))
* **modal:** support pasting into modal inputs and permission entries ([d25a3ba](https://github.com/casonadams/rho/commit/d25a3ba7b3064ba1a40c07de7ac147c82a3ae84c))
* preserve streamed output on terminal resize ([fbae4f2](https://github.com/casonadams/rho/commit/fbae4f2107e6203c824cc9cf47cc675126bf09f6))
* **repl:** retain working activity and handle terminal focus in turn loop ([3142707](https://github.com/casonadams/rho/commit/31427077c158e0ee26ef0830f3663530f7c3974f))
* **ui:** handle terminal resize reactively and redraw cleanly across interactive loops ([8d934d2](https://github.com/casonadams/rho/commit/8d934d217c26c78f7fd9e942c15236bcf7f43ada))
* **ui:** parse node bracket delimiters by earliest opening token ([4064883](https://github.com/casonadams/rho/commit/4064883687c7664af925ae82485219d63002fd74))
* **ui:** preserve output event ordering across stream and standard text batches ([f04721c](https://github.com/casonadams/rho/commit/f04721cb1b933964d6c4e681411e5f13358e90d7))
* **ui:** remove blank lines between bordered cards and window bash widgets ([940340d](https://github.com/casonadams/rho/commit/940340d7d543489bb8ac82cbec3782ef0cda1a78))
* **ui:** reset terminal attributes before border padding and terminate diff lines with sgr reset ([0202b16](https://github.com/casonadams/rho/commit/0202b1642b4bce828304611d4a8e7333258bed9e))
* **ui:** stabilize ctrl+o tool expansion and prevent layout cutoff ([9a9c192](https://github.com/casonadams/rho/commit/9a9c192de4e72db1931e5d87eebed48469f03fb5))
* **ui:** synchronize pty dimensions reactively and heal unnotified terminal resizes ([c652c30](https://github.com/casonadams/rho/commit/c652c30967e37b025f556a21da4805b17c616670))
* **ui:** wrap welcome screen items on word boundaries ([78d510a](https://github.com/casonadams/rho/commit/78d510a7f6d530c2e8540b077839996d27ad157b))


### Performance Improvements

* **deps:** align base64, sha2, and quick-xml to eliminate duplicate crates ([82d783f](https://github.com/casonadams/rho/commit/82d783f0cc31ff31dfe8220255939079555f1a81))


### Documentation

* synchronize positioning across docs and website ([323e5b2](https://github.com/casonadams/rho/commit/323e5b250172354b8e55ffdb06eebde956ccce63))

## [0.6.2](https://github.com/casonadams/rho/compare/v0.6.1...v0.6.2) (2026-09-11)


### Features

* add GPT-6 Astra model support ([6935a33](https://github.com/casonadams/rho/commit/6935a33022fd72a97dfc8ea6a67f2f10a6f730a3))
* **compaction:** adaptive threshold triggering and bounded summary enforcement ([3249719](https://github.com/casonadams/rho/commit/3249719e88255cddec4cd326712dfe721e6c66de))
* **engine:** auto-compact mid-run and cache anthropic prompts ([96864ae](https://github.com/casonadams/rho/commit/96864ae77d55972362db68befffeb0f4b5903e4e))
* **rpc:** concurrent turn loop, interactive tool approvals, and tree commands ([9f67de5](https://github.com/casonadams/rho/commit/9f67de5436592a83f2fa03b252925872f583b4a7))
* **rpc:** protocol schema extensions for tree navigation, session lifecycle, and status events ([25b4456](https://github.com/casonadams/rho/commit/25b44569d5c0f2983df55c305e9a4e9fcaca0386))
* **ui:** adopt COLORFGBG mode announcements through the base 16 palette ([b8d10f4](https://github.com/casonadams/rho/commit/b8d10f4ecddcb9c8595a71e829fe410ff31dcf64))
* **ui:** derive dimmed text from detected terminal colors ([05eff0c](https://github.com/casonadams/rho/commit/05eff0c813aadefa069861bfe64fd75676cf73c1))
* **ui:** label modal input rows with their prompt ([831c6e6](https://github.com/casonadams/rho/commit/831c6e695d439d2dca595d84dbd6e1522acf6691))
* **ui:** strengthen the dim wash on light palettes ([bf0fc58](https://github.com/casonadams/rho/commit/bf0fc5894b6cf9340f903c3a30443817af090bd2))


### Bug Fixes

* **engine:** stream thinking output and cache prompts for all providers ([d34fa36](https://github.com/casonadams/rho/commit/d34fa365340e4df38d9a08f266a1378c29be9acf))
* tolerate blank file type filters ([0506054](https://github.com/casonadams/rho/commit/0506054aa311649758ea225946a595f846ccf45c))
* **ui:** keep modal live-region rows within terminal width ([1a6e8d5](https://github.com/casonadams/rho/commit/1a6e8d54baf9b2a01f2390d51013c3e41411d59d))
* **ui:** truncate autocomplete values to terminal width ([f2f3746](https://github.com/casonadams/rho/commit/f2f3746ba472feee0170cf80194d3581dfe84718))
* **ui:** wash dimmed text 40% of the way toward the background ([73df7ee](https://github.com/casonadams/rho/commit/73df7ee757f812a7642e77fce630c273c58b7273))

## [0.6.1](https://github.com/casonadams/rho/compare/v0.6.0...v0.6.1) (2026-09-08)


### Features

* **quota:** display 5h and weekly remaining limits for antigravity and chatgpt ([354abec](https://github.com/casonadams/rho/commit/354abecb14abbafe4bf6045d12ef8c7fa033ca8a))
* **site:** add www website and GitHub Pages deployment workflow ([498cf85](https://github.com/casonadams/rho/commit/498cf85d9f4669153ac36f621595794ee1eb5363))

## [0.6.0](https://github.com/casonadams/rho/compare/v0.5.1...v0.6.0) (2026-09-07)


### Features

* **repl:** add interactive in-tui login modal and standardize modal ux in agents.md ([780169b](https://github.com/casonadams/rho/commit/780169b03e1667c3daa6564a7c159180c1456fa6))
* **web:** achieve parity with web fetch and search capabilities ([a4dbc57](https://github.com/casonadams/rho/commit/a4dbc57a3390b889a3cc809b03261e607a8fed5b))


### Bug Fixes

* **ui:** make footer git branch discovery test hermetic ([7f91456](https://github.com/casonadams/rho/commit/7f91456844c96b4abd5224e41aac012d1f7f3b8e))

## [0.5.1](https://github.com/casonadams/rho/compare/v0.5.0...v0.5.1) (2026-09-07)


### Bug Fixes

* **ci:** gate macos keychain helper and raise main recursion limit ([53a8c5c](https://github.com/casonadams/rho/commit/53a8c5c2d57e5d79617e309af72727b79afdabd1))
* **session:** prevent cancellation desync on session append and align make test ([529c3d1](https://github.com/casonadams/rho/commit/529c3d12701793074c60490ec304dc352bcd23a9))

## [0.5.0](https://github.com/casonadams/rho/compare/v0.4.0...v0.5.0) (2026-09-07)


### Features

* **engine:** halt turn execution immediately after compaction ([d4d15a6](https://github.com/casonadams/rho/commit/d4d15a63a68ebba5be454588d89438601aa38967))
* **engine:** optimize system prompt with dynamic tools and skill capability gating ([206267a](https://github.com/casonadams/rho/commit/206267a7de74d7fa66ef4b24db668846a509d346))
* **engine:** trigger autocompact at 96% per turn and optimize hot paths ([0bd16d1](https://github.com/casonadams/rho/commit/0bd16d107bd275b7f187ad841f0f6193e1462ec5))
* **layout:** expand modal height dynamically up to 66% terminal height ([9d566b4](https://github.com/casonadams/rho/commit/9d566b47e92064d0ab6476d8587d17204b68f3a3))
* **layout:** render single-row horizontal modal options with overflow sliding window ([cdde5e3](https://github.com/casonadams/rho/commit/cdde5e3c3da7be93656b2d193bea55be220cd6fa))
* **modal:** dynamic banner title and full multiline input navigation ([07f7a55](https://github.com/casonadams/rho/commit/07f7a5598519238ad0fb1b6d4750085f65c72015))
* **modal:** support horizontal option layout in prompts and modal state ([cc34b90](https://github.com/casonadams/rho/commit/cc34b90b5f13991135c5e70d157389106bb6f225))
* **permission:** baseline read-only bash commands and target global config ([e45ce9e](https://github.com/casonadams/rho/commit/e45ce9e0b6de4b879a24dd985f68abb245ad16ce))
* **permission:** break bash commands at natural seams for prompt display and edit prefill ([196dac6](https://github.com/casonadams/rho/commit/196dac65c8a402203574f3a4300e032db3b3488d))
* **permission:** prompt for custom pattern on always allow ([8f45ffd](https://github.com/casonadams/rho/commit/8f45ffde3f787683b4f504e864605cdf60a232cc))
* **repl,layout:** support body viewport scrolling and horizontal modal key navigation ([9085b3a](https://github.com/casonadams/rho/commit/9085b3a8117c4bae730b184e39101603b7913b8b))
* **repl:** handle turn compaction halts in line, live, and headless runners ([4a4a64d](https://github.com/casonadams/rho/commit/4a4a64de5bfff29bf15d859e973e91d95603ac7a))
* **tokens:** adjust auto-compaction threshold and context tracking ([b7d730a](https://github.com/casonadams/rho/commit/b7d730a6ff27bb7242bf90eed10ea8c6a5cb2b54))


### Bug Fixes

* **ci:** correct clippy test flags in workflow ([606d168](https://github.com/casonadams/rho/commit/606d168496fd3d8929ed85a07a2b466bc1febc1c))
* **compactor:** filter prior summaries and preserve intra-node message cuts ([130d477](https://github.com/casonadams/rho/commit/130d47755660dfe83718ae981cfd10fb982b4161))
* **engine:** validate claude code key and format rg limit notices ([5f237cb](https://github.com/casonadams/rho/commit/5f237cbaf95c5fffb71a246950d8903e9be23b1e))
* **layout:** eliminate blank line leakage during modal interaction ([bc6c8b6](https://github.com/casonadams/rho/commit/bc6c8b682c43456d5215f6c66736060b17d449b6))
* **quota:** isolate usage quota caching and display per provider ([58c77e7](https://github.com/casonadams/rho/commit/58c77e7818f4c420cfd22f1eb92fb687e57c5c65))
* **repl,ui:** scope shift+tab navigation to selection menus and modals ([e53d9de](https://github.com/casonadams/rho/commit/e53d9de75fcce0e3d9f57187f5211c6e3fd89635))
* **repl:** clamp modal body scroll to visible content viewport boundary ([511aae2](https://github.com/casonadams/rho/commit/511aae2851bdcabdb0e38c6fdeb9e92f265b34dc))
* **repl:** correct down-arrow navigation in autocomplete menu ([3bd5878](https://github.com/casonadams/rho/commit/3bd5878cd70dff137f1488639b6934a71c2dba12))
* **session:** scope tool-call id uniqueness to assistant messages ([49dda4d](https://github.com/casonadams/rho/commit/49dda4de32fca2d779dcdfd13aa15fa6ce9ce409))
* **tools,ui:** prevent traversal hangs and preserve html comment output ([e17b6f9](https://github.com/casonadams/rho/commit/e17b6f9365c12eb26d7130a49e0c70ef2520aba1))
* **ui:** add interactive thinking modal and theme autocomplete dropdown ([3b00036](https://github.com/casonadams/rho/commit/3b00036e130e7d4450f635a5864c8b52c6c59728))


### Performance Improvements

* optimize hot paths across tools, streaming, and session storage ([6ce5fe2](https://github.com/casonadams/rho/commit/6ce5fe29bb1a2923c618391d0dbc98a63161f119))

## [0.4.0](https://github.com/casonadams/rho/compare/v0.3.0...v0.4.0) (2026-09-05)


### Features

* **cli:** add plugin package grammar and domain models for slice 1 ([dd95761](https://github.com/casonadams/rho/commit/dd95761f1d823adfbada89d279312f1e7cd0f558))
* **cli:** add universal macos binary fallback and display trait for plugin spec ([fed6b97](https://github.com/casonadams/rho/commit/fed6b97809879b19701cd61efe2098598c97284f))
* **cli:** complete slice 1 plugin grammar aliases and release tag spec parsing ([a134fb9](https://github.com/casonadams/rho/commit/a134fb9c33fa2c6fd71f7f2badf48737fddc95fa))
* **cli:** complete slice 1 plugin spec parser and asset matching edge cases ([645904f](https://github.com/casonadams/rho/commit/645904f5b785690e16123ca1de2fdee8309fe80d))
* **cli:** implement plugin listing and safe artifact removal for slice 2 ([e64637c](https://github.com/casonadams/rho/commit/e64637c155f8ab03d2e8ebf2dcde3d5ec1ad20b4))
* **cli:** implement release fetching, archive extraction, and installation for slice 3 ([de8f94b](https://github.com/casonadams/rho/commit/de8f94bb09b0e10292cee5d53e2cf1ddf87d399a))
* **cli:** implement self-update and plugin updates for slice 4 ([2b593ac](https://github.com/casonadams/rho/commit/2b593ac8247cb7a42d5a0ea880f17c8933fbbdb5))
* **cli:** refine plugin deduplication cross-checks and platform matching ([7355a7a](https://github.com/casonadams/rho/commit/7355a7ac17eee23528cb0448722f7a0d0a6b4a82))
* **config:** add permission configuration schema and cli flag ([d7c7ae1](https://github.com/casonadams/rho/commit/d7c7ae1702e1ada7379830207c6951dadc0507b4))
* **permission:** add permission domain engine and policy loader ([89ef26f](https://github.com/casonadams/rho/commit/89ef26f09f063f755976b7599c11bea581af6aef))
* **permission:** integrate in-process permission hook and prompt handling ([68ba7c3](https://github.com/casonadams/rho/commit/68ba7c37d242fb61ac2bf691265fb243b4af7ef6))
* **repl:** clear editor and modal inputs on ctrl-c in idle state ([86703ac](https://github.com/casonadams/rho/commit/86703ace04b6e1488aa07a2f23c20f0942b753c3))
* **repl:** clear editor input on ctrl-c during turns and tool runs ([4c580fa](https://github.com/casonadams/rho/commit/4c580faf8d24f77cc6a47c80b6bd23b9f2240a6e))
* **repl:** unify selection filtering and transitions with draft preservation ([806d670](https://github.com/casonadams/rho/commit/806d67013a079972e8ab79228c395f323bd799ab))
* **session:** auto-prune sessions older than retention days ([3f0f553](https://github.com/casonadams/rho/commit/3f0f5532ed210e40848303d3581278020201a669))
* **tools:** allow fd, rg, and outline to search paths outside workspace ([6a0b35a](https://github.com/casonadams/rho/commit/6a0b35aca7052c5fd89aee4f6b0318b594c6014c))
* **ui:** render selections inside input box with docked draft ([8881001](https://github.com/casonadams/rho/commit/8881001560d54467691aef9fa065f0839231be1b))
* **ui:** separate ctrl-c clear action from escape cancellation ([277f69f](https://github.com/casonadams/rho/commit/277f69f75679fb2af58827596d70beb8aa1880fd))


### Bug Fixes

* **ci:** pass --allow-dirty to cargo publish and sync Cargo.lock ([81c6922](https://github.com/casonadams/rho/commit/81c6922fc534f541268466358b63f6ecc19948c6))
* **config:** eliminate state cache and make config.toml the sole source of truth ([8f9acc9](https://github.com/casonadams/rho/commit/8f9acc9aa1046f91f6c711ce26d269f4b0be11d5))
* **harness-core:** implement RAII drop cleanup for ActivityToken ([3d6b39a](https://github.com/casonadams/rho/commit/3d6b39adc1987d4ec33b284189674c86b30eaab8))
* **repl:** clear active tool and reset idle footer on turn cancellation ([02556cb](https://github.com/casonadams/rho/commit/02556cb2dcfa78894eabd8143201e89afc1701e0))
* **repl:** preserve activity spinner animation while modal is active ([a48c040](https://github.com/casonadams/rho/commit/a48c040cfab80b4c4cea397e8b9191999d3321cd))
* **repl:** reset running tool and active tool in idle update_footer ([eaeafac](https://github.com/casonadams/rho/commit/eaeafac0a2d764884fa31766c57c3addb1070431))
* **ui:** use footer dimmed color for modal bottom hint and options ([918f559](https://github.com/casonadams/rho/commit/918f559d890ab8823e20f16056608ca505ad571d))

## [0.3.0](https://github.com/casonadams/rho/compare/v0.2.3...v0.3.0) (2026-09-05)


### Features

* **async:** convert auth, context, and repl routines to non-blocking I/O ([d4a247c](https://github.com/casonadams/rho/commit/d4a247cb82cd8299935a8a2d08d2a5301e67f561))
* **async:** eliminate blocking I/O across tools, sessions, storage, and repl ([4653957](https://github.com/casonadams/rho/commit/46539573a2582e5931550ca1eb9345d08e9e15ba))
* **context:** enforce workspace confinement and git protection on file transclusion ([37668d1](https://github.com/casonadams/rho/commit/37668d1262dbd38990eb184a105e04c5005941ee))
* **outline:** add tree-sitter grammars and language detection ([c645832](https://github.com/casonadams/rho/commit/c64583275b4c3356d4e08d9f6f6833a75fe6fc6b))
* **outline:** expand language support to Java, C, C++, C#, Ruby, and PHP ([dae2473](https://github.com/casonadams/rho/commit/dae247367cedd97e8749bf3a062c1c6df0d0f090))
* **outline:** implement AST symbol queries and signature extraction ([c522aff](https://github.com/casonadams/rho/commit/c522aff34efce9f1948b367c43f79e09b447a4c3))
* **outline:** implement outline formatting and directory symbol search ([7d1507f](https://github.com/casonadams/rho/commit/7d1507fc0ecb420de687e8f8c5699d321227ef36))
* **outline:** register outline tool in engine, catalog, and system prompt ([09fe8db](https://github.com/casonadams/rho/commit/09fe8db1adf832a015f5304906b6abd56dcb5aa8))


### Bug Fixes

* **config:** ensure saved default model takes precedence over state cache ([d19001f](https://github.com/casonadams/rho/commit/d19001f002d0c136036258cffff7be9f3e3c7b73))
* **config:** prioritize state cache over defaults on startup ([2d32482](https://github.com/casonadams/rho/commit/2d32482a3d0b6daec8d6da4fc0658c4adeb6a2a9))


### Performance Improvements

* **build:** optimize dev and release profiles for speed and binary size ([b237927](https://github.com/casonadams/rho/commit/b23792785a0dc04e003d75422de7e6e6748ef108))
* **build:** prevent ring rebuilds and optimize dev profile compile times ([33a24bb](https://github.com/casonadams/rho/commit/33a24bbb0b8b32ecdf2b366392fd24b4b0f079f6))
* **engine:** switch models in place without full engine rebuild ([d305e9a](https://github.com/casonadams/rho/commit/d305e9a3564c2498876b5bcf7751c8ce660e0b05))

## [0.2.3](https://github.com/casonadams/rho/compare/v0.2.2...v0.2.3) (2026-09-05)


### Features

* **auth:** add Claude OAuth PKCE login and local credential importer ([b82c4fa](https://github.com/casonadams/rho/commit/b82c4faff7547a2698c7e410e3f7380f71386f49))
* **claude:** complete engine wiring, CLI login, and live verification ([bebf794](https://github.com/casonadams/rho/commit/bebf794d05692a33deb6a43242bba7ccab520346))
* **claude:** implement native streaming Messages client and dynamic refresh adapter ([9fd2a8d](https://github.com/casonadams/rho/commit/9fd2a8d33cee9c87ceca39ecc89066680b76bc20))
* **engine:** support switching models during active agent execution ([c146506](https://github.com/casonadams/rho/commit/c1465066be8bb4d1b72167449950a1cae5a39582))
* **presentation:** format fd and rg summaries as directly runnable CLI commands ([cf6aeb3](https://github.com/casonadams/rho/commit/cf6aeb3111e78c42755ddb9d621ce6166383a7ec))
* **provider:** add Claude OAuth provider identity and presets ([3706349](https://github.com/casonadams/rho/commit/37063492405cc151a8cf63c7b020dad5a5044927))


### Bug Fixes

* **repl:** keep /skills picker out of the interactive UI ([5019a45](https://github.com/casonadams/rho/commit/5019a4515111dd34bd3c9bf0e7d199142def1ead))
* **ui:** eliminate interactive layout bounce during model changes and tool turns ([783bbe3](https://github.com/casonadams/rho/commit/783bbe345a9378ffca1ccffefccd942bce6c0dce))
* **ui:** preserve blank line separation above committed tool blocks ([c0560ae](https://github.com/casonadams/rho/commit/c0560ae2d3308dd642d383151f7148f089c15735))
* **ui:** preserve dedicated line break above activity spinner without layout bounce ([222dddc](https://github.com/casonadams/rho/commit/222dddcb30d581056f8c854fe8f8ef4d9e09b3cd))

## [0.2.2](https://github.com/casonadams/rho/compare/v0.2.1...v0.2.2) (2026-09-05)


### Features

* **antigravity:** support multimodal image blocks in tool results ([7479c28](https://github.com/casonadams/rho/commit/7479c288ec08ace400f50a5c3f05ed551fef5d7d))
* **cli:** add system prompt and context file CLI flags ([fed881e](https://github.com/casonadams/rho/commit/fed881e336f23067ade3c2977403c3341b33125f))
* **engine:** fetch ollama-cloud quota and resolve context windows from catalogs ([0ec7331](https://github.com/casonadams/rho/commit/0ec73310b856024a69afba87425cc203911d5275))
* **engine:** intercept tool batches and inject steering interrupts ([915fa3d](https://github.com/casonadams/rho/commit/915fa3d71264400e69f5679fea1a68ba84c026f7))
* **engine:** orchestrate session compaction and context overflow recovery ([3696c32](https://github.com/casonadams/rho/commit/3696c3214e30b6ec69faa8b15035d0c1b704fe57))
* **repl:** stream live turn footer metrics and display system messages ([84a8c20](https://github.com/casonadams/rho/commit/84a8c207c410337257c3de035f21827d5d080140))
* **repl:** wire compact command and branch summarization ([f5e8928](https://github.com/casonadams/rho/commit/f5e8928a33a7f638e8b267e46f31bf612131fde2))
* **repl:** wire interactive steering queue and mid-turn delivery ([fd3a3c9](https://github.com/casonadams/rho/commit/fd3a3c90f53513fec607005d300f2c9239d80198))
* **session:** add serialization, token cut point, and file tracking ([173645d](https://github.com/casonadams/rho/commit/173645d08dccc31baa190827f069bd0a3a97aba7))
* **session:** add summarization prompts and fallback summary generation ([057f1c4](https://github.com/casonadams/rho/commit/057f1c4fec98db6e51a1eba2a6aaa4bf56afa69f))
* **session:** support compaction nodes and tree context projection ([304c78f](https://github.com/casonadams/rho/commit/304c78f02a1bc2f567c59455c7a1d13a0ca3fc02))
* **ui:** add programmatic expansion setters with no-op fast paths ([902e8b3](https://github.com/casonadams/rho/commit/902e8b3557fc5ade47733294fb0527497b9ee830))
* **ui:** adopt 16-color palette mapping with OSC terminal backgrounds and live preview ([2b000a7](https://github.com/casonadams/rho/commit/2b000a7085890f67f6caaec254cb81c66fca8e9c))
* **ui:** bound modal overlay height and truncate body on small terminals ([71b13f4](https://github.com/casonadams/rho/commit/71b13f435d37059d6e984f65336825b39968719d))
* **ui:** bound normal layout height and window editor around cursor ([d195795](https://github.com/casonadams/rho/commit/d195795421400892ffd01556cb9f208f56f9acc5))
* **ui:** clip mermaid diagrams to the render width ([c34196e](https://github.com/casonadams/rho/commit/c34196e49467fc9534502df1b3164fa424bf2d42))
* **ui:** format tokens per second as whole numbers clamped to 1t/s ([bacad04](https://github.com/casonadams/rho/commit/bacad04b65117b0cdec6eb579d8abe19c7d6c2bb))
* **ui:** implement theming engine with built-ins and /theme command ([c39a682](https://github.com/casonadams/rho/commit/c39a6820150c57a129a80c271717d433f358b698))
* **ui:** implement transcript render cache with dual-state item support ([a98aa2d](https://github.com/casonadams/rho/commit/a98aa2dd48a0363f6c7aadaa619994aba750add9))
* **ui:** integrate transcript render cache and synchronized redraw batching ([6aaeffb](https://github.com/casonadams/rho/commit/6aaeffb95c04790a2d2378426832edfc77b5850a))
* **ui:** paint rho's region with theme background and foreground ([5a43a34](https://github.com/casonadams/rho/commit/5a43a3431f8dfb00f70f869ad1bde06b7743986f))
* **ui:** render the startup session picker with rho's themed UI ([8c767af](https://github.com/casonadams/rho/commit/8c767af7328b430e83f994fd741d998bb8044c15))
* **ui:** show a dedicated compacting activity state ([5ba7f89](https://github.com/casonadams/rho/commit/5ba7f898d08613003d9642662e98210ca5adc7b4))
* **ui:** track terminal height and handle vertical resize ([e00c0cf](https://github.com/casonadams/rho/commit/e00c0cfa438061dcb273d0a46390a1a291cd9ca5))


### Bug Fixes

* **auth:** launch windows browser without url truncation ([93c28c4](https://github.com/casonadams/rho/commit/93c28c40880db1bffba1625f59a06572880252ef))
* **engine:** exclude tool streaming deltas and tool execution from tokens per second ([9eb2d3a](https://github.com/casonadams/rho/commit/9eb2d3a7b7a34819db6398f9b4c11b352c035e46))
* **repl:** do not treat absolute file paths as slash commands ([30c211d](https://github.com/casonadams/rho/commit/30c211ddb2377e1073b2d743edb2e3da261a84c2))
* **repl:** suspend interactive ui and drain input during prompts ([5cde319](https://github.com/casonadams/rho/commit/5cde319206442775aae232ad2d475afd3906d330))
* **ui:** omit live widget for fast tools without output ([f1a70f1](https://github.com/casonadams/rho/commit/f1a70f1f5690d91dfbdde53a35a3f4a97b8d0d3c))

## [0.2.1](https://github.com/casonadams/rho/compare/v0.2.0...v0.2.1) (2026-09-04)


### Features

* **auth:** add openrouter oauth pkce support and cli login options ([5c9617d](https://github.com/casonadams/rho/commit/5c9617d059b4fbfcb4509f0d563375ad0f143150))
* **auth:** split login menu into oauth and api key submenus ([04e35c9](https://github.com/casonadams/rho/commit/04e35c967f07fd10bf73dd2054d45225207a7991))
* **config:** restrict external instructions and skills to ~/.agents and update readme ([ea09cc9](https://github.com/casonadams/rho/commit/ea09cc909cd7158cee0901f7d6ae8546163a3d35))
* **mcp:** implement concurrent server loading and lazy background tool initialization ([c08cbee](https://github.com/casonadams/rho/commit/c08cbee42d60c0cad581395ea82c10edf36fd9ff))
* **provider:** classify oauth providers and credential strategies ([d1dfc46](https://github.com/casonadams/rho/commit/d1dfc4645d76d3bf36e7afc345f8dbeff55e3fe6))
* **tools:** make fd pattern argument optional to match all entries ([0431741](https://github.com/casonadams/rho/commit/0431741d1cee151b17a5ff48f723e683f3a03fb1))

## [0.2.0](https://github.com/casonadams/rho/compare/v0.1.7...v0.2.0) (2026-09-04)


### Features

* **antigravity:** add dynamic token provider with 401 force-refresh retry ([05d3299](https://github.com/casonadams/rho/commit/05d3299b1a6871e1389974c39a9b424f6b3a5a90))
* **antigravity:** add rolling quota fetching, parsing, and countdown formatting ([9907ae4](https://github.com/casonadams/rho/commit/9907ae4ae77c4a66d290b2a7d9ff83aaf45c543b))
* **antigravity:** Google OAuth login and Cloud Code Assist provider ([e2e4f4e](https://github.com/casonadams/rho/commit/e2e4f4e347ff01f3580f7016d65f9bdac9e37641))
* **antigravity:** wire shared auth store into engine model builder ([96f6eac](https://github.com/casonadams/rho/commit/96f6eaca694580910ebc9c78209d3b8946c79208))
* **bash:** add CI, GIT_TERMINAL_PROMPT, and PAGER env vars and expand read-only command list ([3bf3b7a](https://github.com/casonadams/rho/commit/3bf3b7a232a4c62864fce52fde005b848556f940))
* **bash:** preserve timeout/error output, add shell resolution, task abort guard, and binary sanitization ([4ca6237](https://github.com/casonadams/rho/commit/4ca62375ea2a2f78a56207636e1e4b2c8e67011e))
* **config:** increase default max_turns from 100 to 250 ([e37523f](https://github.com/casonadams/rho/commit/e37523f862922edf2dd350325068e627c4c4ed39))
* **context:** hierarchical AGENTS.md and skills discovery ([f7d0ffb](https://github.com/casonadams/rho/commit/f7d0ffb621bba43d78106c1842a31ad3f0e0f069))
* **engine:** add quota tracker caching, live refresh, and turn usage context tracking ([89cf8b1](https://github.com/casonadams/rho/commit/89cf8b1371e8689c200269205a2b850a813072a1))
* **engine:** gate tool-result images by provider capability ([5b16966](https://github.com/casonadams/rho/commit/5b16966e4f796c49670e1d6f546f2107f863c5f7))
* **fd:** add line counts, file size stats, line filtering, and sorting ([5face66](https://github.com/casonadams/rho/commit/5face6696fcc013e56fba211d6e736e84f4832ce))
* **input:** wire session actions to SessionTree, SessionResume, and SessionNew ([db678dd](https://github.com/casonadams/rho/commit/db678dd8fcb3bff472060a9e3a4abec3739f2fd9))
* **plugin:** inline select inputs, prefilled host prompts, vim modal nav ([5e2e93a](https://github.com/casonadams/rho/commit/5e2e93a6b99341e05e8fcf83fc888ba1df196855))
* **process:** add ProcessTreeGuard RAII lifecycle and preemptive event loop ([53ece34](https://github.com/casonadams/rho/commit/53ece340947bf8f656aff1d700aef670f4413e63))
* **process:** add ProcessTreeGuard RAII wrapper, Windows tree kill, and global tracking ([e8c509e](https://github.com/casonadams/rho/commit/e8c509ec56ae71b54164cfc39b93e419d8c89ab5))
* **read:** attach images to read results as inline tool-result blocks ([22a0991](https://github.com/casonadams/rho/commit/22a099143324ff6602be6d2823a6d1f0353aa7eb))
* **read:** port pi's image sniffing and resize pipeline as pure functions ([767afbc](https://github.com/casonadams/rho/commit/767afbc6ae0cf9550e99be2b4364bb849935ab20))
* **read:** port pi's truncateHead and actionable truncation UX ([4e55e8d](https://github.com/casonadams/rho/commit/4e55e8d86462a3f39e10f621233d20554b6a678c))
* **repl:** add double-escape tree shortcut and compaction notices ([6943ed0](https://github.com/casonadams/rho/commit/6943ed0583f35e3d04c4494b4ae9df6fc0fd2aaf))
* **repl:** add interactive /settings modal ([2d9d2e4](https://github.com/casonadams/rho/commit/2d9d2e43a81ae0a7bb90da62d2cc6ae42e785939))
* **repl:** add interactive session resume modal with live search ([3347655](https://github.com/casonadams/rho/commit/3347655e628cae7d53be0030e5d9dbf2b0499a50))
* **repl:** hydrate full conversation transcript and prompt history on resume ([fa4d8fd](https://github.com/casonadams/rho/commit/fa4d8fd2faa0f3ad1b3bff9cec782669ede00d15))
* **repl:** interactive conversation tree modal and checkpoint navigation ([aaa0df7](https://github.com/casonadams/rho/commit/aaa0df7cfc2b63af5dd7fb16388e4334b5b588f6))
* **repl:** modularize slash commands and surface live engine diagnostics in /session ([dcf85f8](https://github.com/casonadams/rho/commit/dcf85f81e2d9e2df8a3d7c4774601b41cae3b51f))
* **repl:** persist clipboard images as png and insert path ([2f540a1](https://github.com/casonadams/rho/commit/2f540a159f54a89abbd492c228399548693d4441))
* **repl:** support checkpoint labeling with Shift+L in tree modal ([831f0b9](https://github.com/casonadams/rho/commit/831f0b9925af1a073326e4d89deb90a042eb210e))
* **repl:** throttle live streaming redraws in user bash runner ([730a78a](https://github.com/casonadams/rho/commit/730a78adb7a208759900718f292016359ce09491))
* **repl:** wire bracketed paste and terminal paste events ([b2e6911](https://github.com/casonadams/rho/commit/b2e6911f5bfe87c9f7f0c7c52b168fa706fecc17))
* **repl:** wire OutputAccumulator and disk spooling to user bash runner ([18c5610](https://github.com/casonadams/rho/commit/18c5610b5521a9dfe962dc053128961fc680e5e0))
* **rg:** port pi's truncateLine and byte-capped grep output ([19f653f](https://github.com/casonadams/rho/commit/19f653f077f32f5a0d18490a0d9547e56fd719ba))
* **skills:** add lean and simplify built-ins plus disable_built_in_skills flag ([f048ed4](https://github.com/casonadams/rho/commit/f048ed412c1c11aa28d74861b9bb11be111334a2))
* **tokens:** generalize claude context window matching to 200k ([dfc7430](https://github.com/casonadams/rho/commit/dfc7430b4b1f4c25a562c8d06dbe89372bd7ac34))
* **tools:** add fd tool for bounded file discovery ([f6e4fd7](https://github.com/casonadams/rho/commit/f6e4fd70a209fff101d805004f628f15d93a9ff3))
* **tools:** add rg tool for bounded content search ([47b5085](https://github.com/casonadams/rho/commit/47b5085ad01f502d27348902034a09ebfe97f401))
* **ui:** add direct bash border mode and osc 133 semantic zones ([8a0423e](https://github.com/casonadams/rho/commit/8a0423e1481ca0965cb46f7bf383c55d7784105d))
* **ui:** add in-place running tool widget and streaming user bash runner ([65656d4](https://github.com/casonadams/rho/commit/65656d4697cd948b68e9f805a604e32cea3dcc3f))
* **ui:** add intra-line word diffing and syntax-highlighted read output ([b2023bf](https://github.com/casonadams/rho/commit/b2023bf6582c029b6d0e644c35c9f0e4dcd33de2))
* **ui:** add line numbers to diffs and previews, refine tool streaming and cards ([0660d1b](https://github.com/casonadams/rho/commit/0660d1bb6597085d6e01ea71ad0454b01b6df79f))
* **ui:** align skill read and invocation rendering with pi ([d497578](https://github.com/casonadams/rho/commit/d497578bb0e32e2ce764acb5d72ea3dcb6e7a965))
* **ui:** bound RunningTool output and pre-slice widget layout tail ([e2b1a2d](https://github.com/casonadams/rho/commit/e2b1a2def6ecde529e1cb6aa42a816d057de353b))
* **ui:** clean working spinner and collapse general file reads ([2576ca4](https://github.com/casonadams/rho/commit/2576ca4a112360d7c3f20813d588163e44735387))
* **ui:** collapse large pastes into atomic editor markers ([0445ed0](https://github.com/casonadams/rho/commit/0445ed039d3fdbe57903f835d80ecd386f2e24a4))
* **ui:** decouple Ctrl+T thinking toggle and add compact thinking placeholder ([db16517](https://github.com/casonadams/rho/commit/db165174601f4596c81ec6218290c79cb4aeb30b))
* **ui:** embed rho label in top editor divider ([1f8e659](https://github.com/casonadams/rho/commit/1f8e65903ba13d901e14770c8b1e12fd32b168de))
* **ui:** fuzzy-match selectors and merge provider catalogs from disk ([4f63610](https://github.com/casonadams/rho/commit/4f63610a6a8556005a2802cefa6153e607151117))
* **ui:** gate divider version label behind show_version config ([1acb564](https://github.com/casonadams/rho/commit/1acb5644360c4e33474cc6366d7b14b373b6cf26))
* **ui:** rename divider gating to show_label with opt-in branding ([dac6311](https://github.com/casonadams/rho/commit/dac6311a07727d0635ec8d564b9fe18972f2572b))
* **ui:** render tool outputs when expanded for search and custom tools ([70d976d](https://github.com/casonadams/rho/commit/70d976df28442a2c73e29528e008b9d43190691c))
* **ui:** show crate version in top divider label ([2396000](https://github.com/casonadams/rho/commit/2396000e1ee3f28b4d7997a603bc1adc9eaa055b))
* **ui:** simplify status notices to clean dim text matching pi ([5c884e7](https://github.com/casonadams/rho/commit/5c884e73ce46c9a463e001ef36a628e41a7cd662))
* **ui:** suppress widget card for fast non-streaming tools and route status to footer ([4bc1076](https://github.com/casonadams/rho/commit/4bc10762b5563670199845dd993cd44bc95a6e0e))
* **write,edit:** add atomic writes, CRLF normalization, whitespace mismatch hints, and write module split ([af29f4a](https://github.com/casonadams/rho/commit/af29f4afbaa9211eeb457863ec00bef825994bf3))


### Bug Fixes

* **platform:** serialize clipboard access; align rg output with rg ([9ae5de9](https://github.com/casonadams/rho/commit/9ae5de910f66c3414b47fd0e5d4baf84bea18daf))
* **plugin:** include input field in host select test fixtures ([7f2b0ce](https://github.com/casonadams/rho/commit/7f2b0cef1532001c05bb89995cbd483e45ef0aa0))
* **presentation:** handle multibyte char boundaries in summaries and string truncation ([99d8ef2](https://github.com/casonadams/rho/commit/99d8ef25d2850b9842956b6e03cde47be5d1c65c))
* **process:** kill whole process groups so descendants don't survive ([5b8b4b7](https://github.com/casonadams/rho/commit/5b8b4b7db53bc5a3dd87f4b0f1325bbfb37057d0))
* **repl:** guard /skills picker behind a real terminal ([7b6ce56](https://github.com/casonadams/rho/commit/7b6ce56f96014e53a13162ddc28ee640913f62bf))
* **ui:** add /settings to autocomplete and polish modal layout formatting ([dfa45e3](https://github.com/casonadams/rho/commit/dfa45e31bfa30a7cfd9b500469d384a851a4c82b))
* **ui:** eliminate visual bounce during fast tool execution via event batching and single-frame completion ([273facc](https://github.com/casonadams/rho/commit/273faccd55c45660c5ef8bbfad6b498476f5ba15))
* **ui:** improve markdown stream styling, task lists, and horizontal rules ([6dae443](https://github.com/casonadams/rho/commit/6dae443daf11c5fa34e8c10358751fa83ca76171))
* **ui:** match autocomplete descriptions to the footer dim ([38bea7f](https://github.com/casonadams/rho/commit/38bea7fac85e43a17f5f944a41bf3c2e1dbbcbe0))
* **ui:** normalize markdown and agent output spacing and decompose markdown modules ([0e9c1c0](https://github.com/casonadams/rho/commit/0e9c1c025517c43177b1fa424d7e1cb9a6ac2b5d))
* **ui:** single-frame tool completion and tab-safe output blocks ([f4100f6](https://github.com/casonadams/rho/commit/f4100f6894902e8a93d74070f025ec809702e6ae))
* **ui:** strip trailing markdown blanks and fix interactive layout cursor row ([edb898c](https://github.com/casonadams/rho/commit/edb898c9e7ae131883b957a8918885f5f439e117))


### Miscellaneous Chores

* **release:** keep workspace dependencies in sync ([a793530](https://github.com/casonadams/rho/commit/a793530f397c348a6f05c60558573d1971f44e54))

## [0.1.7](https://github.com/casonadams/rho/compare/v0.1.6...v0.1.7) (2026-09-03)


### Bug Fixes

* **provider:** configure no_proxy and pass api key to gemini client builder ([#7](https://github.com/casonadams/rho/issues/7)) ([7b24314](https://github.com/casonadams/rho/commit/7b243141bfcf81a367e9328701cec4abdc1206ca))

## [0.1.6](https://github.com/casonadams/rho/compare/v0.1.5...v0.1.6) (2026-09-02)


### Features

* **examples:** update node notifier, rag injector, and rust guard to use tui blocks and status footer ([93642a6](https://github.com/casonadams/rho/commit/93642a67903e792ebe828cba3dc68e8647a8ea65))
* **plugin:** support host/tools/list tool reflection, turn lifecycle hooks, and REPL slash command routing ([b9e58d7](https://github.com/casonadams/rho/commit/b9e58d79dbe52262a4967264abd65450389e0663))
* **plugin:** support host/ui/block, host/ui/set_status, RAG document injection, and streaming deltas ([25d246c](https://github.com/casonadams/rho/commit/25d246c86b2ec2dc2ea66841255b9e658acf2edf))


### Bug Fixes

* **ui:** enable vertical padding and transcript line spacing for plugin block cards ([29fb67b](https://github.com/casonadams/rho/commit/29fb67b7c1742acfd1565e0178713637fd9741c8))

## [0.1.5](https://github.com/casonadams/rho/compare/v0.1.4...v0.1.5) (2026-09-02)


### Features

* **examples:** enhance node notifier to emit real-time host notifications ([bbf77ca](https://github.com/casonadams/rho/commit/bbf77ca6eef2511ceedeff038b3cbade2308d2d7))
* **examples:** update python guard example to prompt for every tool call ([9eee18c](https://github.com/casonadams/rho/commit/9eee18c64e1e25d786f2e25b35dc88446bbd8649))


### Bug Fixes

* **examples:** match any rm -rf deletion in python guard example ([ba6a3c3](https://github.com/casonadams/rho/commit/ba6a3c332c802aca748a7089084879435312cc40))

## [0.1.4](https://github.com/casonadams/rho/compare/v0.1.3...v0.1.4) (2026-09-02)


### Features

* **plugin:** implement decoupled rig-native protocol, host bus, and daemon hook ([b7ebfe8](https://github.com/casonadams/rho/commit/b7ebfe8dfb846e57c05f5578fe758c2c353cec83))
* **plugin:** introduce native RhoPlugin trait, hook stack integration, and ecosystem documentation ([9c1876a](https://github.com/casonadams/rho/commit/9c1876a9a49ae88c40d2431252a636083ce1e783))
* **plugin:** introduce official rho-plugin-sdk crate ([2293092](https://github.com/casonadams/rho/commit/2293092401ca2851a5d668bc8696e50fc2881338))
* **plugin:** support dynamic plugin tools in engine builder and add display transformer pipeline ([6510902](https://github.com/casonadams/rho/commit/65109024f5eb9fce9f1da312e679ad1f9f890cbe))
* **plugin:** update REPL /plugin command, CLI inspection, and create-plugin skill for rig-native plugins ([97808f5](https://github.com/casonadams/rho/commit/97808f50f2baa5ed48b6f6c923b2569d3d182d4c))


### Bug Fixes

* **plugin:** make daemon stdout reader concurrent, extend timeout, and enforce fail-closed hooks ([0e6c783](https://github.com/casonadams/rho/commit/0e6c7834afa0e5284eed76f17516b6cc6c2793ab))

## [0.1.3](https://github.com/casonadams/rho/compare/v0.1.2...v0.1.3) (2026-09-02)


### Features

* **provider:** fetch real context windows for local ollama models ([c2f3bdd](https://github.com/casonadams/rho/commit/c2f3bdd34579f1dc1f008a34906d8a39b0ca3326))

## [0.1.2](https://github.com/casonadams/rho/compare/v0.1.1...v0.1.2) (2026-09-02)


### Bug Fixes

* **crates:** add repository and readme metadata ([1211bf1](https://github.com/casonadams/rho/commit/1211bf1e8378d26195070195d79c6ec9755780bc))

## [0.1.1](https://github.com/casonadams/rho/compare/v0.1.0...v0.1.1) (2026-09-02)


### Features

* **agent:** implement autonomous subagents with live streaming and add todo tool ([e4aa852](https://github.com/casonadams/rho/commit/e4aa85275fc872915382267403d4768312bf8cf0))
* **antigravity:** add runtime candidate fallbacks, exponential backoff, and 429/503 retry loop ([79f7d96](https://github.com/casonadams/rho/commit/79f7d96210b93e8e09af36bbd36ab34895776979))
* **antigravity:** parse group quota buckets and format remaining pool in footer ([39504d3](https://github.com/casonadams/rho/commit/39504d32737e39d263147f1a46c89af3949bef9b))
* **auth:** unified OAuth PKCE login, dynamic model discovery, and pi-styled modal UI ([d6ecd40](https://github.com/casonadams/rho/commit/d6ecd40c9878646a0191071fcc87a4c95ba248f9))
* **bash:** add tail truncation, temp spillover, and smooth preview rendering ([7a9b30a](https://github.com/casonadams/rho/commit/7a9b30a94e3e1a2cf353743aca78f7599bc10584))
* **builtin,host:** extract rho-plugin-builtin and remove legacy Extension machinery ([879a919](https://github.com/casonadams/rho/commit/879a91924e3b2b3427aeb7fb5f64d526d089cc0d))
* **cli:** align CLI flags and positional arguments with standard coding-agent conventions ([aeb6ca4](https://github.com/casonadams/rho/commit/aeb6ca4f91c2bf6e18d1ac44aae4e84824d0789d))
* **core:** implement session tree DAG, prompt templates, and headless RPC mode ([4687483](https://github.com/casonadams/rho/commit/4687483db64354f97d9f24ffff0059cdbab6e8f7))
* **engine:** resume thinking spinner between tools and polish session modularization ([f2f8d2c](https://github.com/casonadams/rho/commit/f2f8d2c6d8bec680c6d8353e63f446cd23a8d1d8))
* **harness:** config-defined providers, /reload, and /export without recompile ([debb014](https://github.com/casonadams/rho/commit/debb014b5f8f563d6c71187a8bd0f4439c459173))
* **headless:** support headless build profile and structured NDJSON presenter ([d38f9b7](https://github.com/casonadams/rho/commit/d38f9b7312ea259534cd8e4a114a510c05f16b9d))
* initialize rust-ai agentic coding harness with terminal UI and tools ([4999fed](https://github.com/casonadams/rho/commit/4999fedc0c46a9335a3a27f3666ce9a42dfb3673))
* **intent:** clean question prompt formatting with line break and expand informational prompt detection ([92356f6](https://github.com/casonadams/rho/commit/92356f668a176b9cc420251cffc150e40a33b5c7))
* **intent:** persist and recover active tasks ([1ce3efa](https://github.com/casonadams/rho/commit/1ce3efa3d9a311f6fd4233be34e66d95486cc79b))
* **plugin:** add plugin lifecycle system, embedded skills, and custom oauth support ([973f2d1](https://github.com/casonadams/rho/commit/973f2d1662ef23f108ef405440a1ab0410e7f554))
* **plugin:** add supervised external adapters ([5f3e030](https://github.com/casonadams/rho/commit/5f3e030bae67938f7945af3cae13fcb6856fcf99))
* **plugin:** compose restrictive permission policies at dispatch ([a37b168](https://github.com/casonadams/rho/commit/a37b168496b2bc46283d0ab225a8c0e6dddb9468))
* **plugin:** enhance plugin platform with SDK server helpers, plugin config, and lifecycle events ([1ec6342](https://github.com/casonadams/rho/commit/1ec63420d8ef5efb6cfe81534001ac10680c86a2))
* **plugin:** establish capability platform foundation ([832ffa7](https://github.com/casonadams/rho/commit/832ffa78f78c77edcc69925e82e6c42c5c4a9b10))
* **plugin:** route providers through a neutral runtime ([863c41c](https://github.com/casonadams/rho/commit/863c41c5f711dad913792b7fa978d2164459aca1))
* **plugin:** route tools through capability dispatch ([1e577e4](https://github.com/casonadams/rho/commit/1e577e4df099774d181abc0117150dc9058b6561))
* **plugin:** scan cargo bin and path for plugin discovery ([cf64559](https://github.com/casonadams/rho/commit/cf64559fd3b604089b7e13d71b387694812ff543))
* **prompts:** organize tool prompt definitions into prompts/tools and link to registry ([df0b14b](https://github.com/casonadams/rho/commit/df0b14b45e4f071c4b9b4ae4abdfc868a07b1281))
* **provider:** add native google antigravity oauth subscription support ([5bfd779](https://github.com/casonadams/rho/commit/5bfd779003ebba553e2df647740162af03631279))
* **quota:** order 7d limit before 5h and format countdown without parentheses ([62d7cf8](https://github.com/casonadams/rho/commit/62d7cf81028b77bd06913cfa8628aab323741a8a))
* **repl:** add --continue flag, /session, /compact, /tree, and /rewind commands ([945c67e](https://github.com/casonadams/rho/commit/945c67ec503177ae59abb830be30255b44018371))
* **repl:** add dedicated terminal input reader ([72d6434](https://github.com/casonadams/rho/commit/72d6434e598712d4ad17cc644f228a9ac770c797))
* **repl:** add interactive editor input support ([94db02d](https://github.com/casonadams/rho/commit/94db02d06c2f9a042fbad6dd267b19d28b1cf1aa))
* **repl:** add slash-command completion and richer session display ([80d8874](https://github.com/casonadams/rho/commit/80d887493c5b3d2e2247f20ae1f097634079d324))
* **repl:** align slash commands with standard coding-agent conventions ([77e2ff4](https://github.com/casonadams/rho/commit/77e2ff4ce833a1477b57896bec8cd5ebd3c959a1))
* **repl:** coordinate queued prompts during active runs ([07c82d0](https://github.com/casonadams/rho/commit/07c82d0c450990eaa52d0afb6ab95ee7cddd14aa))
* **repl:** dynamic model discovery and rich argument autocomplete ([9ab8fdf](https://github.com/casonadams/rho/commit/9ab8fdf61d20d05951d9d4d94a389db27ba56054))
* **repl:** enable live editor for TTY sessions ([b6958b2](https://github.com/casonadams/rho/commit/b6958b217bc0705f3243bc66c2c395a91438aca9))
* **repl:** instant fuzzy slash-command autocomplete menu ([e5dd69b](https://github.com/casonadams/rho/commit/e5dd69b6c71ce0376b040219a509e69d022cf621))
* **repl:** restore Tab and Enter as completion acceptance and chaining keys ([c2ff8e3](https://github.com/casonadams/rho/commit/c2ff8e346e578494ba6a92614b71c104a07c2f62))
* **repl:** route command output through renderer ([321b1c5](https://github.com/casonadams/rho/commit/321b1c556e153cdcddff2e3729f3b6eaaf7ce975))
* **repl:** support Tab for both completion acceptance and candidate cycling ([a4bc36a](https://github.com/casonadams/rho/commit/a4bc36a9781934affe61222f05fa055776fb5b37))
* **repl:** support Tab/Shift+Tab cycling through autocomplete dropdown ([5fe680b](https://github.com/casonadams/rho/commit/5fe680b6b0992b6b56aa147e333bfc101e31b141))
* **repl:** unify /model slash command with interactive Model Selector modal ([c96250a](https://github.com/casonadams/rho/commit/c96250aefbc5c20f71441e80404dd075849df0b2))
* **runtime:** add steering queue, MCP tool servers, and parallel tool execution ([6d891ed](https://github.com/casonadams/rho/commit/6d891ed4815243564bd4cfa7e93efa0a5ff48d7f))
* **sdk:** publish the presentation capability contract and ui resolution rules ([69cef8f](https://github.com/casonadams/rho/commit/69cef8fce706def512b1642622bc5173a657312e))
* **skills:** resolve declarative skill overrides across origins ([0f2722e](https://github.com/casonadams/rho/commit/0f2722eaa838b3b7844d77d342935157a46263c7))
* **subagents:** add sub-agent and multi-agent workflow capability plugin ([bf6ba6a](https://github.com/casonadams/rho/commit/bf6ba6aca2022206f40f98868b3189894cf73615))
* **tokens:** add offline token estimation, pre-flight context guardrails, and workspace refactor ([952af2c](https://github.com/casonadams/rho/commit/952af2c399946f1a74a4f846c52b99a86d70b449))
* **tools:** add web_search and web_fetch standard aliases ([1e36ca5](https://github.com/casonadams/rho/commit/1e36ca5aafdf9b82e9a3a4b7feecef06dd384856))
* **tools:** route user questions through UI port ([8f60d29](https://github.com/casonadams/rho/commit/8f60d29f7fc8c088ae4fd7b52e008d9e19f6a76a))
* **tools:** standardize on ask_user_question across prompts and schema ([0634f54](https://github.com/casonadams/rho/commit/0634f54e9a15afd14a925b0db032a02a5f361a5b))
* **ui:** add ANSI synchronized output buffering and clean up test expectations ([ccf8af5](https://github.com/casonadams/rho/commit/ccf8af57500c1503696de2169874254832d8a516))
* **ui:** add async updating tool blocks, streaming tail output, and ctrl+o expansion ([f1015f9](https://github.com/casonadams/rho/commit/f1015f97638d98224711bb995c6aa2077301aa1f))
* **ui:** add interactive denial feedback for bash commands and write diff previews ([393b057](https://github.com/casonadams/rho/commit/393b057b49504682ffd856825e4d035082b5fc26))
* **ui:** add interactive event port ([7b3cdf9](https://github.com/casonadams/rho/commit/7b3cdf9f4a9760341aff802624f636a0b8942093))
* **ui:** add shortcut keys, fuzzy model selector, and keybindings engine ([57f3f85](https://github.com/casonadams/rho/commit/57f3f859c1903bb0f55ce3e195931b7c50a2260b))
* **ui:** add tool diff previews, queued message display with Alt+Up dequeue, and input-frame styled modals ([c163cda](https://github.com/casonadams/rho/commit/c163cda86d8a5c8099d79b0d2c98174314b19398))
* **ui:** animate active footer status ([785f73a](https://github.com/casonadams/rho/commit/785f73a22eb8c3e50b9468fabb13a182973b5f7f))
* **ui:** clean denial reason formatting and enhance question option layout ([5a37513](https://github.com/casonadams/rho/commit/5a37513683b9fea68ca505e4e0d7685454bdddcf))
* **ui:** define interactive terminal state ([1dacbb4](https://github.com/casonadams/rho/commit/1dacbb4f54b134b654b9faae1718f2ea48121e56))
* **ui:** format diffs in diff code blocks, remove artificial indent, and support editable command verification ([6e1475c](https://github.com/casonadams/rho/commit/6e1475c7ebaf51a003ca32fb3fba659aa32748d2))
* **ui:** format interactive footer matching pi status-line plugin ([6719b12](https://github.com/casonadams/rho/commit/6719b126c22d92a33561e45e3bbd091166a59cb4))
* **ui:** reflow full transcript on terminal resize and ctrl+o global expand ([2267fb1](https://github.com/casonadams/rho/commit/2267fb15358e87e0988897fae51fc9d6ebe69c83))
* **ui:** render transcript blocks and semantic markdown ([d935fdf](https://github.com/casonadams/rho/commit/d935fdf77a04a5313ef4aab71071753161a851d4))
* **ui:** render working spinner above the input and strip it from the footer ([eedf5d2](https://github.com/casonadams/rho/commit/eedf5d2b009b423fca03ff366465a78d531a46c6))
* **ui:** request approvals through interactive port ([e174dd4](https://github.com/casonadams/rho/commit/e174dd4e84cc4a963145be701c42b632c8ab9088))
* **ui:** route renderer output through event port ([9a3bd9c](https://github.com/casonadams/rho/commit/9a3bd9c4c909008497ec0398e62b059ca0d0a9c0))
* **ui:** stream prose and thinking live word-by-word with clean vertical rhythm ([1d870e6](https://github.com/casonadams/rho/commit/1d870e6753964422bf613dde858279a29048b6ea))


### Bug Fixes

* address review findings for safety, concurrency, and validation ([79aeb18](https://github.com/casonadams/rho/commit/79aeb18e083ffebd82d29909719bb2fad8330e18))
* **antigravity:** capture and preserve thoughtSignature on tool calls with observation text fallback ([92c721d](https://github.com/casonadams/rho/commit/92c721d8d4be2905f613179b4cd3609428618ff3))
* **antigravity:** enforce strict turn role alternation, correct tool response naming, and target active model quota ([078de47](https://github.com/casonadams/rho/commit/078de4744dce6e41a80776cd6ff9b8bfe0a50f2e))
* **antigravity:** ensure root object schema without injecting type into nested properties ([bb745a5](https://github.com/casonadams/rho/commit/bb745a53e2cf6dbeb37c33c463fafec962d4f3af))
* **antigravity:** parse wrapped SSE response and ensure non-empty assistant turns ([70803a1](https://github.com/casonadams/rho/commit/70803a1de1cd01d20d60bdc7fcbce5ecbc7874ca))
* **antigravity:** propagate detailed provider errors and include standard system instructions ([fa3f283](https://github.com/casonadams/rho/commit/fa3f2839c374efcf25e4964a99a39f40d66cd091))
* **antigravity:** strip meta schemas from tool declarations, add toolConfig validated, and format output/error tool responses ([2542e06](https://github.com/casonadams/rho/commit/2542e06fe3ac1ffd269eeb49e241a4e5a064f784))
* **antigravity:** use application/json headers, auto-refresh tokens, and add models catalog fallback ([d38cbd6](https://github.com/casonadams/rho/commit/d38cbd67518da06c6e77fd58c463143ad6f68e36))
* **approval:** persist session approvals across turns and fix modal top border width ([26592e4](https://github.com/casonadams/rho/commit/26592e4a9b47ee5933b17380deb18b132590c683))
* **auth:** add antigravity to interactive login provider selection list ([a4d94c0](https://github.com/casonadams/rho/commit/a4d94c0c90d820dbb4f1af9f6548891e95562521))
* **auth:** allow login/logout for custom provider names; pin reload semantics ([9115b3a](https://github.com/casonadams/rho/commit/9115b3a0fca1a3fc6f016152ecdf0da9b06b013b))
* **config:** add AI_THINKING_LEVEL env var parsing to merge::apply_env_overrides ([eeb1874](https://github.com/casonadams/rho/commit/eeb1874acc8c44ff5cbecd40f8345b13ee49c910))
* **engine:** auto-select configured provider or local model on startup when default provider has no key ([badf3fb](https://github.com/casonadams/rho/commit/badf3fbab1622c172851ab9db6820d584951f16e))
* **engine:** remove silent model fallback in builder and rebuild engine on model cycle ([806dac8](https://github.com/casonadams/rho/commit/806dac8b193b972cb127680d2f0c2e465ab272c5))
* **engine:** strictly honor user selected model and provider without fallback ([6a39b7a](https://github.com/casonadams/rho/commit/6a39b7a19600f41de883bd7f01e86e0bd7bd7ffb))
* **intent:** accept boolean progress encodings ([497bbde](https://github.com/casonadams/rho/commit/497bbdee6fc483ffb54129d7b8c3689b890edb25))
* **intent:** prevent unverified completion claims ([44e857b](https://github.com/casonadams/rho/commit/44e857bab909e393869394da1743a555adb0abe2))
* **intent:** reconcile completion state ([defc354](https://github.com/casonadams/rho/commit/defc35490030d4568ec07146ad8ad7a01c155d7a))
* **intent:** skip tracking informational turns ([3d0cbc1](https://github.com/casonadams/rho/commit/3d0cbc162f5ffd34bbed1d9b9c14316d204c65bf))
* **repl:** align autocomplete keys exactly with pi.tui editor contract ([0fe349d](https://github.com/casonadams/rho/commit/0fe349d226ccd602615326e77aee5e88296b5a07))
* **repl:** always discover and list local Ollama models regardless of active provider ([9e58f68](https://github.com/casonadams/rho/commit/9e58f68f2eb2282de79b4a4d610a5ddc0e2fa735))
* **repl:** chain autocomplete dropdown on command acceptance ([758a801](https://github.com/casonadams/rho/commit/758a80102c1ee6cc22b976d5173a478b7bb3ce09))
* **repl:** prevent active input starvation ([649fb30](https://github.com/casonadams/rho/commit/649fb30f38cad6c7fdbd6e5b96502bec5fce9557))
* **repl:** restore boundary-aware input history ([619d892](https://github.com/casonadams/rho/commit/619d89255287ab5e43675e3752019e6103228d98))
* **subagents:** implement 4-tier model resolution cascade and test default_model ([46ce534](https://github.com/casonadams/rho/commit/46ce534c312bc138186a193ce3388613a3173ec2))
* **subagents:** unpin explore template model to allow default_model inheritance ([b0e1940](https://github.com/casonadams/rho/commit/b0e19409490e0c03f44a497165c0dc3b15a2eb0e))
* **todo:** make tool arguments parse reliably and inline generated schemas ([64fbcfa](https://github.com/casonadams/rho/commit/64fbcfab67eb03e725ec21852f8e05f1573b0d36))
* **tools:** normalize boolean subschemas in tool argument definitions ([037f6ab](https://github.com/casonadams/rho/commit/037f6abd53a91249c0d2a793d7384060b09d5ca5))
* **tui:** properly match Shift+Tab across all terminal BackTab and Shift+Tab key encodings ([6569f9b](https://github.com/casonadams/rho/commit/6569f9b7422c3a9bdaf9f896f977c70eaeebbbc2))
* **tui:** update thinking level in-place on footer and match Pi border colors ([c3e8187](https://github.com/casonadams/rho/commit/c3e8187c474aaf74aba67aad3661defc90734bbb))
* **ui:** add blank spacer line above spinner and sync cursor offset ([591ab8e](https://github.com/casonadams/rho/commit/591ab8e654ebebddd373dc84078f2e1ddb1fe056))
* **ui:** buffer terminal writes to eliminate footer and cursor flicker ([fef2018](https://github.com/casonadams/rho/commit/fef20184ae8cdba193389be1bbba84b7c0eb79e9))
* **ui:** calculate context remaining and LLM generation tokens/sec accurately ([3071c39](https://github.com/casonadams/rho/commit/3071c39be52b8a76198356799a0b9f9b3451460d))
* **ui:** correct context usage percentage calculation and formatting ([5b90705](https://github.com/casonadams/rho/commit/5b90705a750984c6fb73a0144de0c3930ce06ca3))
* **ui:** eliminate streaming flicker and anchor editor cursor position ([ca9da40](https://github.com/casonadams/rho/commit/ca9da40312f3b755ca31d83ba21b613d83a1c9ad))
* **ui:** enable direct text entry and auto-input mode for open-ended questions ([ca96475](https://github.com/casonadams/rho/commit/ca96475c5c7e838de1c6233418b326ff54368409))
* **ui:** format fetch on single line and simplify search tool display ([f45ac4f](https://github.com/casonadams/rho/commit/f45ac4f98f415b2394fe4d65ba49355d3c4e3d99))
* **ui:** hide hardware cursor during active model streaming ([014cff8](https://github.com/casonadams/rho/commit/014cff8772e83fc2baba1710a788f11b77f2b986))
* **ui:** keep hardware cursor visible at prompt input across streaming and idle states ([001d641](https://github.com/casonadams/rho/commit/001d64102968b313c1f51d21d5f7aebaa4d31b69))
* **ui:** keep streaming cursor relative ([7a14111](https://github.com/casonadams/rho/commit/7a141111821160f2430f5b8c8766d9eedb3611a9))
* **ui:** navigate active multiline drafts ([9e2078f](https://github.com/casonadams/rho/commit/9e2078f8fbaad0ef6bfb0a12b733e234068860aa))
* **ui:** preserve background color across inner ANSI resets in styled blocks ([8e96f5e](https://github.com/casonadams/rho/commit/8e96f5e3c69a84a9cc5160625ac69331d696a2de))
* **ui:** preserve full bash output and make tool finish rendering atomic ([082eead](https://github.com/casonadams/rho/commit/082eead0070dd8efcc3602fc79ec3d760f76cdb5))
* **ui:** preserve live editor cursor state ([80b8a5c](https://github.com/casonadams/rho/commit/80b8a5ca2b6c6b698c6634756f07e91810bfa768))
* **ui:** preserve non-table pipe text ([fe0f8fd](https://github.com/casonadams/rho/commit/fe0f8fdefe5e9cb3a912a960c12b6868f201a31d))
* **ui:** preserve streamed line suffixes ([5a5f8af](https://github.com/casonadams/rho/commit/5a5f8af57c99fea3cbe5bc017faea33de4069b2b))
* **ui:** preserve streamed output lines ([7566eeb](https://github.com/casonadams/rho/commit/7566eeb45982030fbebb3718d0bb2ae6dba87315))
* **ui:** preserve table row buffering during streaming to render formatted unicode tables ([99f4cc7](https://github.com/casonadams/rho/commit/99f4cc7d20e1c43035731df991ec7f73d4e50a91))
* **ui:** prevent duplicate assistant response output on transcript push ([ae0a368](https://github.com/casonadams/rho/commit/ae0a3689fcd04af04b8e5673178fb6f88c7d4ca1))
* **ui:** remove block horizontal padding and restore live mermaid rendering ([55963c0](https://github.com/casonadams/rho/commit/55963c043225b0b10f145c920d93c26774b16b0b))
* **ui:** render permission prompts and questions as modal overlay box ([31be32d](https://github.com/casonadams/rho/commit/31be32ddde972865a6f31e069ec4467be91c7755))
* **ui:** render working spinner above the input frame like pi ([7bd32ed](https://github.com/casonadams/rho/commit/7bd32ed94eaecccbbfd6c1d22b4767d0259ee82b))
* **ui:** separate active tool blocks from preceding transcript output ([072650b](https://github.com/casonadams/rho/commit/072650b5cb6a7d0ab236c4ea979ac092675868ef))
* **ui:** update footer state and redraw on turn completion ([54a7a58](https://github.com/casonadams/rho/commit/54a7a5896a73fc7c2346ce0a3b80dcbf614911e4))


### Performance Improvements

* remove unbounded hot paths found in performance audit ([517e33e](https://github.com/casonadams/rho/commit/517e33e4c3b4f04a89022b53863f003029d1646b))
* **ui:** coalesce streamed terminal output ([71b994e](https://github.com/casonadams/rho/commit/71b994ed62c3848295ab6c4e5ae7119191cc3c8f))
