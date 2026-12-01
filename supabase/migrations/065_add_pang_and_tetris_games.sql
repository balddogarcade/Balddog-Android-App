-- 065_add_pang_and_tetris_games.sql
-- Agrega pang, atetris, tetrisp (con ranking 1CC) y tetrisp2 (sin ranking) a public.games.

INSERT INTO public.games (
    slug, title, system, rom_filename, ipfs_cid, sha256, crc32, size_bytes,
    max_players, is_coop, cover_url, max_valid_score, score_config,
    game_name, adb_title, short_title, manufacturer, year, genre, serie,
    players, nplayers, emulator_name, input_controls, input_buttons, buttons_colors,
    history, history_copyright_long, youtube_video_id,
    url_image_ingame, url_image_title, url_image_marquee, url_image_cabinet, url_image_flyer, url_icon
) VALUES (
    'pang', 'Pang (World)', 'Arcade', 'pang.zip', 'QmNrLuoumrN5KvRxpcDWMNR4CGDwGit5VEfsm2wYo4NNYZ', 'de71bcb354cf889fb9911f6140b4fb23dfa2f4811cd8703c8841defb251de2f2', '1f78ea48', 418020,
    2, true, 'https://ypsienauihfrzesknwvt.supabase.co/storage/v1/object/public/covers/pang.webp', 9999999, '{"lboard": "STA:0xH000A=1_0xH1B50=1::CAN:0=1::SUB:0xH000A=0::VAL:A:b0xH023C*10000000_A:b0xH023D*100000_A:b0xH023E*1000_M:b0xH023F*10", "verified": true, "max_valid_score": 9999999}'::jsonb,
    'pang', 'Pang (World)', 'Pang', 'Mitchell', '1989', 'Shooter / Balloon Popping', 'Pang!',
    2, '2P sim', 'Mame 0.289 (jul-31 2026)', 'joystick (4-way)', 2, 'P1_COIN:Black:;P1_START:Black:;P1_BUTTON1:Yellow:;P1_BUTTON2:Yellow:;P1_JOYSTICK:Red:;P2_COIN:Black:;P2_START:Black:;P2_BUTTON1:Yellow:;P2_BUTTON2:Yellow:;P2_JOYSTICK:Red:',
    'Arcade Video game published 37 years ago:

Pang (c) 1989 Mitchell Corp.

Export release. Game developed in Japan. See the original Japanese release for more information; "Pomping World".

- TRIVIA -

Pang was released in December 1989 in Europe.

A bootleg version was released in 1990.

- PORTS -

* CONSOLES: 
Amstrad GX4000 [EU] (1990) 
[EU] Sony PlayStation (june.1998) "Super Pang Collection [Model SLES-00043]" 

* HANDHELDS: 
[EU] Nintendo Game Boy (1993) "Pang [Model DMG-AG-NOE]"  
[AU] Sony PSP (jul.11, 2007) "Capcom Puzzle World" 
[EU] Sony PSP (jul.13, 2007) "Capcom Puzzle World [Model ULES-00647]" 

* COMPUTERS: 
[EU] Commodore Amiga (1989) 
[EU] Amstrad CPC (1990) 
[EU] Atari ST (1990) 
[EU] Commodore C64 (1991) 
[EU] Sinclair ZX Spectrum (1991) 

* OTHERS: 
Mobile phone [Nokia 7650] (2003)

- SERIES -

1. Pang (1989)
2. Super Pang (1990)
3. Pang! 3 [B-Board 94916-10] (1995)
4. Mighty! Pang [Green Board] (2000)
5. Pang - Magical Michael (2010, Nintendo DS)

- CONTRIBUTE -

Edit this entry: https://www.arcade-history.com/game/1929/?o=2', 'Information provided by
Arcade History
http://www.arcade-history.com
(C) Copyright Alexis Bousiges', '_NYkdezxfKE',
    'https://gateway.pinata.cloud/ipfs/QmcHxpwynaynsyWkyjAwQek5Wf8uVDS6xVsYeDucvTitSm', 'https://gateway.pinata.cloud/ipfs/QmcusVGTkQHipHTa9XLhctRe7CnzQd8nHB46Q1PDBEKGBZ', 'https://gateway.pinata.cloud/ipfs/QmTmaxozRdTaTjPMaqNgwhJgUmt7cpjrZfWhWzmxfxg7Qy', 'https://gateway.pinata.cloud/ipfs/QmPQfuJLuLoAPykXdXNvSsZ3nuYUP1RRkGZsXYNGAdbC2t', 'https://gateway.pinata.cloud/ipfs/QmTVDfvaoX15YVe7JuHNBqNS5kRmCqxf3hHx7NpAwiMvHS', 'https://gateway.pinata.cloud/ipfs/QmcFHi6UsjfkgfqN7SvJGhAYDsFDzpTKV7wdpLmV7DUmmu'
)
ON CONFLICT (slug) DO UPDATE SET
    title = EXCLUDED.title,
    system = EXCLUDED.system,
    rom_filename = EXCLUDED.rom_filename,
    ipfs_cid = EXCLUDED.ipfs_cid,
    sha256 = EXCLUDED.sha256,
    crc32 = EXCLUDED.crc32,
    size_bytes = EXCLUDED.size_bytes,
    max_players = EXCLUDED.max_players,
    is_coop = EXCLUDED.is_coop,
    cover_url = EXCLUDED.cover_url,
    max_valid_score = EXCLUDED.max_valid_score,
    score_config = EXCLUDED.score_config,
    game_name = EXCLUDED.game_name,
    adb_title = EXCLUDED.adb_title,
    short_title = EXCLUDED.short_title,
    manufacturer = EXCLUDED.manufacturer,
    year = EXCLUDED.year,
    genre = EXCLUDED.genre,
    serie = EXCLUDED.serie,
    players = EXCLUDED.players,
    nplayers = EXCLUDED.nplayers,
    emulator_name = EXCLUDED.emulator_name,
    input_controls = EXCLUDED.input_controls,
    input_buttons = EXCLUDED.input_buttons,
    buttons_colors = EXCLUDED.buttons_colors,
    history = EXCLUDED.history,
    history_copyright_long = EXCLUDED.history_copyright_long,
    youtube_video_id = EXCLUDED.youtube_video_id,
    url_image_ingame = EXCLUDED.url_image_ingame,
    url_image_title = EXCLUDED.url_image_title,
    url_image_marquee = EXCLUDED.url_image_marquee,
    url_image_cabinet = EXCLUDED.url_image_cabinet,
    url_image_flyer = EXCLUDED.url_image_flyer,
    url_icon = EXCLUDED.url_icon;

INSERT INTO public.games (
    slug, title, system, rom_filename, ipfs_cid, sha256, crc32, size_bytes,
    max_players, is_coop, cover_url, max_valid_score, score_config,
    game_name, adb_title, short_title, manufacturer, year, genre, serie,
    players, nplayers, emulator_name, input_controls, input_buttons, buttons_colors,
    history, history_copyright_long, youtube_video_id,
    url_image_ingame, url_image_title, url_image_marquee, url_image_cabinet, url_image_flyer, url_icon
) VALUES (
    'atetris', 'Tetris (Atari)', 'Arcade', 'atetris.zip', 'Qmb8mB3tL8pfebxSrizR3iq2dHqR3xWH7vduL96K6zAEii', '0a8c5d8fbb80f5dd9d1abac8271c992a1d8b7b0673285c9ab48ac5fb27a91184', '819a02e5', 53954,
    2, true, 'https://ypsienauihfrzesknwvt.supabase.co/storage/v1/object/public/covers/atetris.webp', 999999, '{"lboard": "STA:0xH10C2=1::CAN:0=1::SUB:0xH10C2=0::VAL:Q:0xH0D92>=48_Q:0xH0D94=13_B:v48_M:0xH0D92$Q:0xH0D92>=48_Q:0xH0D94>=48_Q:0xH0D96=13_A:0xH0D92*10_B:v480_B:v48_M:0xH0D94$Q:0xH0D92>=48_Q:0xH0D96>=48_Q:0xH0D98=13_A:0xH0D92*100_B:v4800_A:0xH0D94*10_B:v480_B:v48_M:0xH0D96$Q:0xH0D92>=48_Q:0xH0D98>=48_Q:0xH0D9A=13_A:0xH0D92*1000_B:v48000_A:0xH0D94*100_B:v4800_A:0xH0D96*10_B:v480_B:v48_M:0xH0D98$Q:0xH0D92>=48_Q:0xH0D9A>=48_Q:0xH0D9C=13_A:0xH0D92*10000_B:v480000_A:0xH0D94*1000_B:v48000_A:0xH0D96*100_B:v4800_A:0xH0D98*10_B:v480_B:v48_M:0xH0D9A$Q:0xH0D92>=48_Q:0xH0D9C>=48_Q:0xH0D9E=13_A:0xH0D92*100000_B:v4800000_A:0xH0D94*10000_B:v480000_A:0xH0D96*1000_B:v48000_A:0xH0D98*100_B:v4800_A:0xH0D9A*10_B:v480_B:v48_M:0xH0D9C", "verified": true, "max_valid_score": 999999}'::jsonb,
    'atetris', 'Tetris (set 1)', 'Tetris', 'Atari Games', '1988', 'Puzzle / Drop', 'Tetris',
    2, '2P sim', 'Mame 0.289 (jul-31 2026)', 'joystick (3-way)', 1, 'P1_COIN:Red:;P1_START:Red:;P1_BUTTON1:Red:Rotate;P1_JOYSTICK:Black:;P2_COIN:Blue:;P2_START:Blue:;P2_BUTTON1:Blue:;P2_JOYSTICK:Black:;P1_JOYSTICK_RIGHT:Black:Right;P1_JOYSTICK_LEFT:Black:Left;P1_JOYSTICK_DOWN:Black:Down;P1_JOYSTICK_UP:Black:',
    'Arcade Video game published 37 years ago:

Tetris (c) 1989 Atari Games.

Tetris is a legendary tile-matching puzzle game for one or two players in which a random sequence of Tetriminos (geometric shapes composed of four square blocks) fall down the playing field and must be destroyed by positioning them to form complete horizontal lines.

The Tetriminos can be moved left and right and can be rotated 90 degrees. When a complete horizontal line is created, it gets destroyed and any block above the deleted line will fall. Once a certain number of lines have been cleared, the player progresses to the next stage, in which the Tetriminos begin to fall faster, giving players less time to plan and react.

The game''s seven tetrominos are:
* I (also a "straight polyomino"): four blocks in a straight line.
* O (also a "square polyomino"): four blocks in a 2×2 square.
* T (also a "T-polyomino"): a row of three blocks with one added below the center.
* J: a row of three blocks with one added below the right side.
* L: a row of three blocks with one added below the left side.
* S: two stacked horizontal dominoes with the top one offset to the right.
* Z: two stacked horizontal dominoes with the top one offset to the left.

All seven Tetriminos are capable of single and double line clears. The I, J, and L pieces are able to clear triples. Only the I Tetrimino has the capacity to clear four lines simultaneously and this is referred to as a "Tetris".

The game ends when the stack of Tetriminos reaches the top of the playing field and no new Tetriminos are able to enter the play-field.

- TECHNICAL -

Upright model

GAME ID: 136066

Main CPU: MOS Technology M6502 (@ 1.789772 Mhz)
Sound Chips: (2x) POKEY (@ 1.789772 Mhz)

Players: 2
Control: 8-way joystick
Buttons: 1

- TRIVIA -

Even if the title screen says 1988, Atari''s Tetris was released in February 1989.

Tetris is a classic and easily the most famous puzzle-themed video game of all time and is still one of the most popular games today.

Inspired by a pentominoes game he played as a child, Alexey Pajitnov created "Tetris" on an Electronica 60 and released it on June 6, 1984 while he was working for the Dorodnitsyn Computing Centre of the Academy of Science of the Soviet Union in Moscow. He derived its name from the Greek numerical prefix tetra- (all of the game''s pieces contain four segments) and tennis, Pajitnov''s favorite sport. The game was ported to the IBM PC by Vadim Gerasimov and started to spread around Moscow. 

Due to the Soviets'' political structure at the time, the inventor, Alexey Pajitnov was not able to patent his game and earned no royalties from the game. This also gave rise to many unofficial "Tetris" clones for all manner of machines.

"Tetris" created a rights war when it was released. Several different companies attempted to secure publishing rights to various consoles and due to some miscommunication, Atari (owners of Tengen) thought they had the rights to publish Tetris on the NES. After selling a great number of copies, they found out that they didn''t own the rights and had to pull the remaining copies off the shelf. A licensed version was  planned but never released. This is a shame as the Tengen version is considered superior to the later Nintendo version. Tengen''s version has split-screen multi-player, 2 player versus mode, computer versus mode and co-op mode. 

A pirate version was released by ''Video Games'' in 1989 (See ''Updates'' for more information).

- UPDATES -

The bootleg version (made by ''Video Games'') shares a different ''Staff screen'' (See Staff section for the original), here is the bootleg one:
Project leader: James Bond
Video Graphics: Tom Catson
Engineer: Ted Tedious
Technician: Log Dreaming
Audio: Bill Cody

- SCORING -

Placing a piece: 0 to 500 points

Filling lines across:
Single: 50 points.
Double: 150 points.
Triple: 400 points.
Quadruple ''tetris'': 900 points.

Starting on round 4: 20,000 points.
Starting on round 7: 40,000 points.

The end of round bonus depends on how many incomplete lines the player has at the bottom of the well when the round ends:
0 lines: 2,100 points.
2 lines: 1,710 points.
3 lines: 1,530 points.
4 lines: 1,360 points.
5 lines: 1,200 points.
6 lines: 1,050 points.
7 lines: 910 points.
8 lines: 780 points.
9 lines: 660 points.
10 lines: 550 points.
11 lines: 450 points.
12 lines: 360 points.
13 lines: 280 points.
14 lines: 210 points.
15 lines: 150 points.
16 lines: 100 points.
17 lines: 60 points.
18 lines: 30 points.
19 lines: 10 points.

- TIPS AND TRICKS -

While on attract mode, if you pull player 1 joystick to the left and player 2 joystick to the right simultaneously the demo steps into its next phase. If you repeat it a few times the music will start playing...

If you tap the ''rotate'' buttons when the guy in the doorway is doing his ''victory dance'' a hook will reach out from the side and drag him away by the neck. If you do it when he is just dropping down to do the ''Cossack Kicks'', he''ll dodge the hook the first time, but get caught by it on the return.

- STAFF -

Project leader: Kelly Turner
Programmed by: Norm Avellar, Kelly Turner, Ed Logg
Video graphics by: Kris Moser
Engineer: Doug Snyder
Technician: Glenn Mcnamara
Audio by: Brad Fuller

- PORTS -

* CONSOLES:
[US] Nintendo NES "Tetris" by Tengen.

- CONTRIBUTE -

Edit this entry: https://www.arcade-history.com/game/2874/?o=2', 'Information provided by
Arcade History
http://www.arcade-history.com
(C) Copyright Alexis Bousiges', '2ucRrnjHuos',
    'https://gateway.pinata.cloud/ipfs/QmXh2piWuBtuEdWNy32uYAimPRybfXwKLEi99r3uompreo', 'https://gateway.pinata.cloud/ipfs/QmNhskA13ypizpJqexXJAgMZs9njtw2VaNWrLSmwuusZbQ', 'https://gateway.pinata.cloud/ipfs/QmcNQ5BmPczXsfGVyXZhPWHuXp7rGdvgFwD7oB1xEQANSd', 'https://gateway.pinata.cloud/ipfs/QmfAYQAHwMWHTuKobP9KUgZ51sKzFsRaHhhkvyg3X8m8Uz', 'https://gateway.pinata.cloud/ipfs/Qmeo5xYDMSfzhqeTRBcwJEwDdrgWeR5pHyohWN967yH2e9', 'https://gateway.pinata.cloud/ipfs/QmQEFCwRF7n7pGhxcNnGnX4Z6vzfxBnCXa8CuWWbiXaXWS'
)
ON CONFLICT (slug) DO UPDATE SET
    title = EXCLUDED.title,
    system = EXCLUDED.system,
    rom_filename = EXCLUDED.rom_filename,
    ipfs_cid = EXCLUDED.ipfs_cid,
    sha256 = EXCLUDED.sha256,
    crc32 = EXCLUDED.crc32,
    size_bytes = EXCLUDED.size_bytes,
    max_players = EXCLUDED.max_players,
    is_coop = EXCLUDED.is_coop,
    cover_url = EXCLUDED.cover_url,
    max_valid_score = EXCLUDED.max_valid_score,
    score_config = EXCLUDED.score_config,
    game_name = EXCLUDED.game_name,
    adb_title = EXCLUDED.adb_title,
    short_title = EXCLUDED.short_title,
    manufacturer = EXCLUDED.manufacturer,
    year = EXCLUDED.year,
    genre = EXCLUDED.genre,
    serie = EXCLUDED.serie,
    players = EXCLUDED.players,
    nplayers = EXCLUDED.nplayers,
    emulator_name = EXCLUDED.emulator_name,
    input_controls = EXCLUDED.input_controls,
    input_buttons = EXCLUDED.input_buttons,
    buttons_colors = EXCLUDED.buttons_colors,
    history = EXCLUDED.history,
    history_copyright_long = EXCLUDED.history_copyright_long,
    youtube_video_id = EXCLUDED.youtube_video_id,
    url_image_ingame = EXCLUDED.url_image_ingame,
    url_image_title = EXCLUDED.url_image_title,
    url_image_marquee = EXCLUDED.url_image_marquee,
    url_image_cabinet = EXCLUDED.url_image_cabinet,
    url_image_flyer = EXCLUDED.url_image_flyer,
    url_icon = EXCLUDED.url_icon;

INSERT INTO public.games (
    slug, title, system, rom_filename, ipfs_cid, sha256, crc32, size_bytes,
    max_players, is_coop, cover_url, max_valid_score, score_config,
    game_name, adb_title, short_title, manufacturer, year, genre, serie,
    players, nplayers, emulator_name, input_controls, input_buttons, buttons_colors,
    history, history_copyright_long, youtube_video_id,
    url_image_ingame, url_image_title, url_image_marquee, url_image_cabinet, url_image_flyer, url_icon
) VALUES (
    'tetrisp', 'Tetris Plus', 'Arcade', 'tetrisp.zip', 'QmYAPcwhjkWCrZes5D5aZUUt6xyu5newTwhEQNRzzDRBWa', '76e5c3d9487a723a7defd1401cc9fec66c35a7d14e5ec5c084c169d44c31ee88', 'e0cc735c', 6027601,
    2, true, 'https://ypsienauihfrzesknwvt.supabase.co/storage/v1/object/public/covers/tetrisp.webp', 99999999, '{"lboard": "STA:0xH0CCD4=1::CAN:0=1::SUB:0xH0CCD4=0::VAL:0xX0CC98", "verified": true, "max_valid_score": 99999999}'::jsonb,
    'tetrisp', 'Tetris Plus (ver 1.0)', 'Tetris Plus', 'Jaleco / BPS', '1995', 'Puzzle / Drop', 'Tetris Plus',
    2, '2P sim', 'Mame 0.289 (jul-31 2026)', 'joystick (8-way)', 5, 'P1_COIN:Orange:;P1_START:Orange:;P1_BUTTON1:Green:Rotate;P1_BUTTON2:Green:Rotate;P1_JOYSTICK:Black:;P2_COIN:Orange:;P2_START:Orange:;P2_BUTTON1:Green:;P2_BUTTON2:Green:;P2_JOYSTICK:Black:;P1_JOYSTICK_UP:Black:Up;P1_JOYSTICK_DOWN:Black:Down;P1_JOYSTICK_LEFT:Black:Left;P1_JOYSTICK_RIGHT:Black:Right',
    'Jaleco Mega System 32 cart. published 31 years ago:

Tetris Plus (c) 1995 Jaleco.

- TECHNICAL -

Jaleco Mega System 32 hardware

Players: 2
Control: 8-way joystick
Buttons: 2

- TRIVIA -

Released in December 1995.

Developed by BPS (Bullet Proof Software).

- TIPS AND TRICKS -

* Expert Level: Hold Start Button then input code: [Up, Right, Down, Left]x3 in Puzzle Mode Level Selection screen. If it''s accepted, Expert Level item will appear.

- STAFF -

Game designer: Tarou Sasahara
Programmers: Rerorero, -M-
Graphic designers: Tatsuhiro Suzuki (Suzuki Tatsuhiro), Pyonkey Matsuo, Hiroshi Shigesawa (Shigesawa Hiroshi)
Sound: NIS, Kazuo Sawa
Special Thanks: Norifumi Hara

- PORTS -

* CONSOLES:
[JP] Nintendo Game Boy (dec.1996)
[JP] Sony PlayStation (sep.1996)
[EU] Sony PlayStation (oct.1997)
[JP] Sega Saturn (aug.1996)

- SERIES -

1. Tetris Plus (1995)
2. Tetris Plus 2 (1997)

- CONTRIBUTE -

Edit this entry: https://www.arcade-history.com/game/2876/?o=2', 'Information provided by
Arcade History
http://www.arcade-history.com
(C) Copyright Alexis Bousiges', 'xkZvu7iyiu8',
    'https://gateway.pinata.cloud/ipfs/QmYNiSd8yuzrEV7pQcWHiXpncZQnare34ahfQxM8uD3ULL', 'https://gateway.pinata.cloud/ipfs/QmfN7yRTiF4NuqtbEdHdceG5dP3tg1vqaQ4wxEyLPbcCyd', 'https://gateway.pinata.cloud/ipfs/QmaMii6EvnEXEXUhtkfskNc6Nyip9g3AgJNE7QZb9BAsU7', NULL, 'https://gateway.pinata.cloud/ipfs/QmdbkGqNADaxWKVYaRjpphHJJ2QDKLddm82ELePmq4ZDAB', 'https://gateway.pinata.cloud/ipfs/QmPRzBrBrUdbSw5WmXarCpjc1n4tsaepU8hEekMJ2qaVjD'
)
ON CONFLICT (slug) DO UPDATE SET
    title = EXCLUDED.title,
    system = EXCLUDED.system,
    rom_filename = EXCLUDED.rom_filename,
    ipfs_cid = EXCLUDED.ipfs_cid,
    sha256 = EXCLUDED.sha256,
    crc32 = EXCLUDED.crc32,
    size_bytes = EXCLUDED.size_bytes,
    max_players = EXCLUDED.max_players,
    is_coop = EXCLUDED.is_coop,
    cover_url = EXCLUDED.cover_url,
    max_valid_score = EXCLUDED.max_valid_score,
    score_config = EXCLUDED.score_config,
    game_name = EXCLUDED.game_name,
    adb_title = EXCLUDED.adb_title,
    short_title = EXCLUDED.short_title,
    manufacturer = EXCLUDED.manufacturer,
    year = EXCLUDED.year,
    genre = EXCLUDED.genre,
    serie = EXCLUDED.serie,
    players = EXCLUDED.players,
    nplayers = EXCLUDED.nplayers,
    emulator_name = EXCLUDED.emulator_name,
    input_controls = EXCLUDED.input_controls,
    input_buttons = EXCLUDED.input_buttons,
    buttons_colors = EXCLUDED.buttons_colors,
    history = EXCLUDED.history,
    history_copyright_long = EXCLUDED.history_copyright_long,
    youtube_video_id = EXCLUDED.youtube_video_id,
    url_image_ingame = EXCLUDED.url_image_ingame,
    url_image_title = EXCLUDED.url_image_title,
    url_image_marquee = EXCLUDED.url_image_marquee,
    url_image_cabinet = EXCLUDED.url_image_cabinet,
    url_image_flyer = EXCLUDED.url_image_flyer,
    url_icon = EXCLUDED.url_icon;

INSERT INTO public.games (
    slug, title, system, rom_filename, ipfs_cid, sha256, crc32, size_bytes,
    max_players, is_coop, cover_url, max_valid_score, score_config,
    game_name, adb_title, short_title, manufacturer, year, genre, serie,
    players, nplayers, emulator_name, input_controls, input_buttons, buttons_colors,
    history, history_copyright_long, youtube_video_id,
    url_image_ingame, url_image_title, url_image_marquee, url_image_cabinet, url_image_flyer, url_icon
) VALUES (
    'tetrisp2', 'Tetris Plus 2', 'Arcade', 'tetrisp2.zip', 'QmXa2xVNFthm6mzH6mc24jzjqVB6dS8dcy7RbWbEJNE9yq', 'c0320e2e8396197ada91e237e6bfd19b0adbae2676b32fa54696a97763ee87bc', '7c17e10d', 7113345,
    2, true, 'https://ypsienauihfrzesknwvt.supabase.co/storage/v1/object/public/covers/tetrisp2.webp', NULL, NULL,
    'tetrisp2', 'Tetris Plus 2 (World, V2.8)', 'Tetris Plus 2', 'Jaleco / The Tetris Company', '1997', 'Puzzle / Drop', 'Tetris Plus',
    2, '2P sim', 'Mame 0.289 (jul-31 2026)', 'joystick (8-way)', 3, 'P1_COIN:Orange:;P1_START:Orange:;P1_BUTTON1:Green:Rotate Clockwise;P1_BUTTON2:Green:Rotate Anti Clockwise;P1_BUTTON3:Green:Bomb;P1_JOYSTICK:Black:;P2_COIN:Orange:;P2_START:Orange:;P2_BUTTON1:Green:;P2_BUTTON2:Green:;P2_BUTTON3:Green:;P2_JOYSTICK:Black:;P1_JOYSTICK_UP:Black:;P1_JOYSTICK_DOWN:Black:Drop;P1_JOYSTICK_LEFT:Black:Left;P1_JOYSTICK_RIGHT:Black:Right',
    'Arcade Video game published 29 years ago:

Tetris Plus 2 (c) 1997 Jaleco.

This game features some very nice gameplay. There''s the addition of an ingame character who wanders on the blocks while you play. Secondly there''s a storyline for the game. You get different bonuses on your journey as you keep going on. The game gets quite challenging after you''ve played some levels.

- TECHNICAL -

Players: 2
Control: 8-way joystick
Buttons: 3 (ROTATE LEFT, ROTAGE RIGHT, BOMB)

Alternate version runs on the Jaleco Mega System 32 hardware.

- TRIVIA -

Released in September 1997.

- TIPS AND TRICKS -

* Expert Level: Hold Start Button then input code: [Up, Right, Down, Left]x3 in Puzzle Mode Level Selection screen. If it''s accepted, Expert Level item will appear.

- STAFF -

Developed by The Tetris Company.

Character voices -Joshuko-: Sachiko Sugawara
Directors: Taro Sasahara, YU1 Sekine
Programmers: Shuji Ohno, Koichi Satoh
Graphic designers: Takashi Hashizume, Pyonkey Matsuo, Satoshi Higashida, Koichi Narita, Tatsuhiro Suzuki, Hiroshi Shigesawa, Ken Kogawa
Sound: Kenichi Kamio

- SERIES -

1. Tetris Plus (1995)
2. Tetris Plus 2 (1997)

- CONTRIBUTE -

Edit this entry: https://www.arcade-history.com/game/2877/?o=2', 'Information provided by
Arcade History
http://www.arcade-history.com
(C) Copyright Alexis Bousiges', 'P5uSj-cSn7k',
    'https://gateway.pinata.cloud/ipfs/QmfAWtFXBVXNizX9vjRZFJPWAdqE1WVo7aMXA1jhBtEVT3', 'https://gateway.pinata.cloud/ipfs/QmNrNu3ZJjuRHC2fa3YZtLynJGiZHP6G8nXMezBMDRiBXb', NULL, NULL, 'https://gateway.pinata.cloud/ipfs/QmVTq5pqvy4FrLGhNgDF8PxJMmhNi2QZKgPmsZXNhqf1B3', 'https://gateway.pinata.cloud/ipfs/QmYgpwbRoxz5V6n65vTdYi3S9JM62gtNdtgC59xseCpZXY'
)
ON CONFLICT (slug) DO UPDATE SET
    title = EXCLUDED.title,
    system = EXCLUDED.system,
    rom_filename = EXCLUDED.rom_filename,
    ipfs_cid = EXCLUDED.ipfs_cid,
    sha256 = EXCLUDED.sha256,
    crc32 = EXCLUDED.crc32,
    size_bytes = EXCLUDED.size_bytes,
    max_players = EXCLUDED.max_players,
    is_coop = EXCLUDED.is_coop,
    cover_url = EXCLUDED.cover_url,
    max_valid_score = EXCLUDED.max_valid_score,
    score_config = EXCLUDED.score_config,
    game_name = EXCLUDED.game_name,
    adb_title = EXCLUDED.adb_title,
    short_title = EXCLUDED.short_title,
    manufacturer = EXCLUDED.manufacturer,
    year = EXCLUDED.year,
    genre = EXCLUDED.genre,
    serie = EXCLUDED.serie,
    players = EXCLUDED.players,
    nplayers = EXCLUDED.nplayers,
    emulator_name = EXCLUDED.emulator_name,
    input_controls = EXCLUDED.input_controls,
    input_buttons = EXCLUDED.input_buttons,
    buttons_colors = EXCLUDED.buttons_colors,
    history = EXCLUDED.history,
    history_copyright_long = EXCLUDED.history_copyright_long,
    youtube_video_id = EXCLUDED.youtube_video_id,
    url_image_ingame = EXCLUDED.url_image_ingame,
    url_image_title = EXCLUDED.url_image_title,
    url_image_marquee = EXCLUDED.url_image_marquee,
    url_image_cabinet = EXCLUDED.url_image_cabinet,
    url_image_flyer = EXCLUDED.url_image_flyer,
    url_icon = EXCLUDED.url_icon;
