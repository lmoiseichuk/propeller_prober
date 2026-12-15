// propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//
// pictures.js: a picture made for white paper, shown on a dark screen. The PD trigger's guide
// (doc/usb_pd.png, beside the supply on Home and in Set up's check) is a screenshot: black letters
// and lines on white, and a photo of the trigger. While the device prefers dark, an <img> with
// data-dark-keep="left,top,right,bottom" is drawn again with its white made the panel's colour
// and its ink the text's, and the box it names, the photo, kept as it is; light again, the
// picture is its own.
//
// Each pixel outside the box is taken as ink laid over white, and by how much: the least of its
// three channels is the white left showing, so a letter's soft edge, part ink and part white,
// becomes part text colour and part panel, and stays soft. Black ink becomes the text's colour;
// coloured ink, the guide's arrows, moves toward it only by as much as it is grey, so that it
// keeps some of its colour.

/** The scheme the pictures follow. */
const DARK = "(prefers-color-scheme: dark)";

/** **The box a data-dark-keep names**, `left,top,right,bottom` in the picture's pixels, each edge
 *  kept; null for none, or for four numbers that make no box. */
export function keptBox(text) {
  if (typeof text !== "string" || text.trim() === "") {
    return null;
  }
  const parts = text.split(",");
  if (parts.length !== 4) {
    return null;
  }
  const numbers = [];
  for (const part of parts) {
    const number = Number(part.trim());
    if (part.trim() === "" || !Number.isInteger(number) || number < 0) {
      return null;
    }
    numbers.push(number);
  }
  const [left, top, right, bottom] = numbers;
  if (right < left || bottom < top) {
    return null;
  }
  return { left, top, right, bottom };
}

/** **A colour as the page writes it**, `#rrggbb`, as [red, green, blue]; null for anything else. */
export function rgbOf(text) {
  const found = /^#([0-9a-f]{2})([0-9a-f]{2})([0-9a-f]{2})$/i.exec(String(text).trim());
  if (found === null) {
    return null;
  }
  return [Number.parseInt(found[1], 16), Number.parseInt(found[2], 16), Number.parseInt(found[3], 16)];
}

/** **The pixels made for a dark screen, in place**: `data`, a picture's RGBA bytes, `width`
 *  pixels across; each pixel outside `keep` (null keeps none) has its white made `page` and its
 *  ink moved toward `text`, both [red, green, blue]. Alpha is left as it is. */
export function darkPixels(data, width, keep, page, text) {
  for (let start = 0; start + 3 < data.length; start += 4) {
    const pixel = start / 4;
    const x = pixel % width;
    const y = (pixel - x) / width;
    const kept = keep !== null && x >= keep.left && x <= keep.right && y >= keep.top && y <= keep.bottom;
    if (kept) {
      continue;
    }
    const channels = [data[start], data[start + 1], data[start + 2]];
    const least = Math.min(...channels);
    // How much ink covers the white: none for white, all of it for a colour with no white in it.
    const cover = 1 - least / 255;
    if (cover <= 0) {
      data[start] = page[0];
      data[start + 1] = page[1];
      data[start + 2] = page[2];
      continue;
    }
    // The ink as if laid whole, the white taken out of each channel.
    const laid = channels.map((channel) => (channel - least) / cover);
    // How coloured the ink is, 0 for black or grey, 1 for a pure colour: so far it keeps its own.
    const coloured = (Math.max(...laid) - Math.min(...laid)) / 255;
    const towardText = 1 - coloured / 2;
    for (let channel = 0; channel < 3; channel += 1) {
      const moved = laid[channel] + (text[channel] - laid[channel]) * towardText;
      data[start + channel] = Math.round(moved * cover + page[channel] * (1 - cover));
    }
  }
}

/** **Every picture of `root` with a data-dark-keep**, shown as the device's scheme asks, now and
 *  whenever it changes. A browser without matchMedia shows the pictures as they are. */
export function startPictures(root) {
  if (typeof window.matchMedia !== "function") {
    return;
  }
  const scheme = window.matchMedia(DARK);
  const apply = () => {
    for (const picture of root.querySelectorAll("img[data-dark-keep]")) {
      showPicture(picture, scheme);
    }
  };
  // Safari before 14 has addListener alone; a browser with neither shows them as they are now.
  if (typeof scheme.addEventListener === "function") {
    scheme.addEventListener("change", apply);
  } else if (typeof scheme.addListener === "function") {
    scheme.addListener(apply);
  }
  apply();
}

/** One picture in the scheme now: its own source when light; when dark, the copy drawn for dark,
 *  made once its own pixels are in. */
function showPicture(picture, scheme) {
  if (picture.dataset.light === undefined) {
    picture.dataset.light = picture.getAttribute("src");
  }
  if (!scheme.matches) {
    picture.src = picture.dataset.light;
    return;
  }
  if (picture.dataset.dark !== undefined) {
    picture.src = picture.dataset.dark;
    return;
  }
  // A picture in a closed <details> loads only once opened: drawn then.
  if (picture.complete && picture.naturalWidth > 0) {
    drawDark(picture, scheme);
  } else {
    picture.addEventListener("load", () => drawDark(picture, scheme), { once: true });
  }
}

/** The dark copy drawn on a canvas from the picture's own pixels, kept, and shown while the
 *  scheme is still dark. Any failure leaves the picture as it is: it reads either way. */
function drawDark(picture, scheme) {
  if (picture.dataset.dark !== undefined || !scheme.matches) {
    return;
  }
  const style = window.getComputedStyle(document.documentElement);
  const page = rgbOf(style.getPropertyValue("--panel"));
  const text = rgbOf(style.getPropertyValue("--text"));
  if (page === null || text === null) {
    return;
  }
  try {
    const canvas = document.createElement("canvas");
    canvas.width = picture.naturalWidth;
    canvas.height = picture.naturalHeight;
    const context = canvas.getContext("2d");
    context.drawImage(picture, 0, 0);
    const image = context.getImageData(0, 0, canvas.width, canvas.height);
    darkPixels(image.data, canvas.width, keptBox(picture.dataset.darkKeep), page, text);
    context.putImageData(image, 0, 0);
    picture.dataset.dark = canvas.toDataURL("image/png");
    picture.src = picture.dataset.dark;
  } catch (error) {
    console.error("a picture could not be drawn for dark:", error);
  }
}
