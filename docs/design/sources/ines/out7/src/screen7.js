/* Ines, round 7: one screen, any version. ?v=1|2|3 &hover=1 (Thu 17 hovered, its popup up) */
const S7 = {};
S7.screen = (root, v, hover) => {
  const V = VIEW[v].f;
  K.el('img', 'abs', root, { left: 0, top: 0, width: '1920px', height: '1080px' }).src = '../assets/backdrop_photo.png';
  if (V.under) V.under(root, hover);
  V.topbar(root);
  V.tasks(root);
  V.board(root, hover);
  K.CELLS.forEach((c, i) => V.cell(root, i, c, hover));
  V.clock(root);
  V.next(root);
  if (!hover) { V.weather(root); V.notes(root); }
  else { V.popup(root); K.cursor(root, 905, 250); }
  if (V.over) V.over(root, hover);
};
