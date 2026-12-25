/* Cyber (A33, sixth look): a night-city HUD. Midnight glass, aqua vector lines with bright corner brackets,
   cut corners, a holographic band on the window you act on, a technical sans and a mono readout clock.
   Registered here, after looks.js; its own rules are in look-cyber.css. */
LOOKS.push(['cyber', 'Cyber', 'a night-city HUD: midnight glass, aqua vector lines, corner brackets, a holographic band']);
/* neutrals go to midnight blue and get darker; Dusk's purple surfaces (today's tint, routines) go to aqua */
PAL.cyber = { nh: 252, nk: .7, nt: .004, ah: 186, ak: .78, sk: 1.05, lo: .76 };
/* the frame: cut corners, a dark face and a dim inner hairline. Its outer line is left open ('.') so the CSS can
   draw it as one line that is bright near each corner (the brackets) and dim along the run of the edge */
LKSPR.cyberhud = ['..AAAAAAAA..', '.AB......BA.', 'ABDDDDDDDDBA', 'A.DEEEEEED.A', 'A.DE....ED.A', 'A.DE....ED.A', 'A.DE....ED.A', 'A.DE....ED.A', 'A.DEEEEEED.A', 'ABDDDDDDDDBA', '.AB......BA.', '..AAAAAAAA..'];
LKFRAME.cyber = ['cyberhud', { A: '#02040a', B: '#5ef6dc', D: '#0a1424', E: '#173a52' }];
LKFRAME['cyber-act'] = ['cyberhud', { A: '#02040a', B: '#e2fffa', D: '#0c1830', E: '#2c6a86' }];
