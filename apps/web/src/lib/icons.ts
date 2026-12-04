/**
 * Icônes du site : Pixelarticons (MIT, https://pixelarticons.com), grille 24 × 24 en pixels.
 * Chaque icône est importée une par une pour ne pas embarquer les 1 036 fichiers du paquet ;
 * en ajouter une = une ligne ici.
 */
import arrowLeft from 'pixelarticons/svg/arrow-left.svg?raw';
import arrowRight from 'pixelarticons/svg/arrow-right.svg?raw';
import chart from 'pixelarticons/svg/chart.svg?raw';
import check from 'pixelarticons/svg/check.svg?raw';
import chevronDown from 'pixelarticons/svg/chevron-down.svg?raw';
import chevronLeft from 'pixelarticons/svg/chevron-left.svg?raw';
import chevronRight from 'pixelarticons/svg/chevron-right.svg?raw';
import chevronUp from 'pixelarticons/svg/chevron-up.svg?raw';
import clock from 'pixelarticons/svg/clock.svg?raw';
import close from 'pixelarticons/svg/close.svg?raw';
import code from 'pixelarticons/svg/code.svg?raw';
import copy from 'pixelarticons/svg/copy.svg?raw';
import download from 'pixelarticons/svg/download.svg?raw';
import externalLink from 'pixelarticons/svg/external-link.svg?raw';
import eye from 'pixelarticons/svg/eye.svg?raw';
import file from 'pixelarticons/svg/file.svg?raw';
import flag from 'pixelarticons/svg/flag.svg?raw';
import gamepad from 'pixelarticons/svg/gamepad.svg?raw';
import github from 'pixelarticons/svg/github.svg?raw';
import globe from 'pixelarticons/svg/globe.svg?raw';
import heart from 'pixelarticons/svg/heart.svg?raw';
import home from 'pixelarticons/svg/home.svg?raw';
import human from 'pixelarticons/svg/human.svg?raw';
import image from 'pixelarticons/svg/image.svg?raw';
import infoBox from 'pixelarticons/svg/info-box.svg?raw';
import link from 'pixelarticons/svg/link.svg?raw';
import mail from 'pixelarticons/svg/mail.svg?raw';
import menu from 'pixelarticons/svg/menu.svg?raw';
import moon from 'pixelarticons/svg/moon.svg?raw';
import pause from 'pixelarticons/svg/pause.svg?raw';
import play from 'pixelarticons/svg/play.svg?raw';
import plus from 'pixelarticons/svg/plus.svg?raw';
import redo from 'pixelarticons/svg/redo.svg?raw';
import reload from 'pixelarticons/svg/reload.svg?raw';
import search from 'pixelarticons/svg/search.svg?raw';
import server from 'pixelarticons/svg/server.svg?raw';
import sliders from 'pixelarticons/svg/sliders.svg?raw';
import sun from 'pixelarticons/svg/sun.svg?raw';
import trash from 'pixelarticons/svg/trash.svg?raw';
import undo from 'pixelarticons/svg/undo.svg?raw';
import upload from 'pixelarticons/svg/upload.svg?raw';
import user from 'pixelarticons/svg/user.svg?raw';
import users from 'pixelarticons/svg/users.svg?raw';
import warning from 'pixelarticons/svg/warning-diamond.svg?raw';
import zoomIn from 'pixelarticons/svg/zoom-in.svg?raw';
import zoomOut from 'pixelarticons/svg/zoom-out.svg?raw';

// Outils de dessin des éditeurs de skin et de cape.
import brushIcon from 'pixelarticons/svg/brush.svg?raw';
import eraserIcon from 'pixelarticons/svg/eraser.svg?raw';
import flipIcon from 'pixelarticons/svg/flip-horizontal-2.svg?raw';
import handIcon from 'pixelarticons/svg/hand.svg?raw';
import minusIcon from 'pixelarticons/svg/minus.svg?raw';
import pencilIcon from 'pixelarticons/svg/pencil.svg?raw';
import pipetteIcon from 'pixelarticons/svg/pipette.svg?raw';
import squareIcon from 'pixelarticons/svg/square.svg?raw';

export const ICONS = {
  brush: brushIcon,
  eraser: eraserIcon,
  flip: flipIcon,
  hand: handIcon,
  minus: minusIcon,
  pencil: pencilIcon,
  pipette: pipetteIcon,
  square: squareIcon,
  'arrow-left': arrowLeft,
  'arrow-right': arrowRight,
  chart,
  check,
  'chevron-down': chevronDown,
  'chevron-left': chevronLeft,
  'chevron-right': chevronRight,
  'chevron-up': chevronUp,
  clock,
  close,
  code,
  copy,
  download,
  'external-link': externalLink,
  eye,
  file,
  flag,
  gamepad,
  github,
  globe,
  heart,
  home,
  human,
  image,
  info: infoBox,
  link,
  mail,
  menu,
  moon,
  pause,
  play,
  plus,
  redo,
  reload,
  search,
  server,
  sliders,
  sun,
  trash,
  undo,
  upload,
  user,
  users,
  warning,
  'zoom-in': zoomIn,
  'zoom-out': zoomOut,
} as const;

export type IconName = keyof typeof ICONS;

/** Le contenu du SVG, sans sa balise <svg> : le composant Icon pose la sienne. */
export function iconBody(name: IconName): string {
  return ICONS[name].replace(/^[\s\S]*?<svg[^>]*>/, '').replace(/<\/svg>\s*$/, '');
}
