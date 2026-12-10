<?php

/** @var int */
#[Mago\AvailableSince(80100)]
const IMG_AVIF = 256;

/** @var int */
const IMG_GIF = 1;

/** @var int */
const IMG_JPG = 2;

/** @var int */
const IMG_JPEG = 2;

/** @var int */
const IMG_PNG = 4;

/** @var int */
const IMG_WBMP = 8;

/** @var int */
const IMG_XPM = 16;

/** @var int */
const IMG_WEBP = 32;

/** @var int */
const IMG_BMP = 64;

/** @var int */
const IMG_TGA = 128;

/** @var int */
#[Mago\AvailableSince(80100)]
const IMG_WEBP_LOSSLESS = 101;

/** @var int */
const IMG_COLOR_TILED = -5;

/** @var int */
const IMG_COLOR_STYLED = -2;

/** @var int */
const IMG_COLOR_BRUSHED = -3;

/** @var int */
const IMG_COLOR_STYLEDBRUSHED = -4;

/** @var int */
const IMG_COLOR_TRANSPARENT = -6;

/** @var int */
const IMG_ARC_ROUNDED = 0;

/** @var int */
const IMG_ARC_PIE = 0;

/** @var int */
const IMG_ARC_CHORD = 1;

/** @var int */
const IMG_ARC_NOFILL = 2;

/** @var int */
const IMG_ARC_EDGED = 4;

/** @var int */
const IMG_GD2_RAW = 1;

/** @var int */
const IMG_GD2_COMPRESSED = 2;

/** @var int */
const IMG_FLIP_HORIZONTAL = 1;

/** @var int */
const IMG_FLIP_VERTICAL = 2;

/** @var int */
const IMG_FLIP_BOTH = 3;

/** @var int */
const IMG_EFFECT_REPLACE = 0;

/** @var int */
const IMG_EFFECT_ALPHABLEND = 1;

/** @var int */
const IMG_EFFECT_NORMAL = 2;

/** @var int */
const IMG_EFFECT_OVERLAY = 3;

/** @var int */
const IMG_EFFECT_MULTIPLY = 4;

/** @var int */
const IMG_CROP_DEFAULT = 0;

/** @var int */
const IMG_CROP_TRANSPARENT = 1;

/** @var int */
const IMG_CROP_BLACK = 2;

/** @var int */
const IMG_CROP_WHITE = 3;

/** @var int */
const IMG_CROP_SIDES = 4;

/** @var int */
const IMG_CROP_THRESHOLD = 5;

/** @var int */
const IMG_BELL = 1;

/** @var int */
const IMG_BESSEL = 2;

/** @var int */
const IMG_BILINEAR_FIXED = 3;

/** @var int */
const IMG_BICUBIC = 4;

/** @var int */
const IMG_BICUBIC_FIXED = 5;

/** @var int */
const IMG_BLACKMAN = 6;

/** @var int */
const IMG_BOX = 7;

/** @var int */
const IMG_BSPLINE = 8;

/** @var int */
const IMG_CATMULLROM = 9;

/** @var int */
const IMG_GAUSSIAN = 10;

/** @var int */
const IMG_GENERALIZED_CUBIC = 11;

/** @var int */
const IMG_HERMITE = 12;

/** @var int */
const IMG_HAMMING = 13;

/** @var int */
const IMG_HANNING = 14;

/** @var int */
const IMG_MITCHELL = 15;

/** @var int */
const IMG_POWER = 17;

/** @var int */
const IMG_QUADRATIC = 18;

/** @var int */
const IMG_SINC = 19;

/** @var int */
const IMG_NEAREST_NEIGHBOUR = 16;

/** @var int */
const IMG_WEIGHTED4 = 21;

/** @var int */
const IMG_TRIANGLE = 20;

/** @var int */
const IMG_AFFINE_TRANSLATE = 0;

/** @var int */
const IMG_AFFINE_SCALE = 1;

/** @var int */
const IMG_AFFINE_ROTATE = 2;

/** @var int */
const IMG_AFFINE_SHEAR_HORIZONTAL = 3;

/** @var int */
const IMG_AFFINE_SHEAR_VERTICAL = 4;

/** @var int */
const GD_BUNDLED = 0;

/** @var int */
const IMG_FILTER_NEGATE = 0;

/** @var int */
const IMG_FILTER_GRAYSCALE = 1;

/** @var int */
const IMG_FILTER_BRIGHTNESS = 2;

/** @var int */
const IMG_FILTER_CONTRAST = 3;

/** @var int */
const IMG_FILTER_COLORIZE = 4;

/** @var int */
const IMG_FILTER_EDGEDETECT = 5;

/** @var int */
const IMG_FILTER_GAUSSIAN_BLUR = 7;

/** @var int */
const IMG_FILTER_SELECTIVE_BLUR = 8;

/** @var int */
const IMG_FILTER_EMBOSS = 6;

/** @var int */
const IMG_FILTER_MEAN_REMOVAL = 9;

/** @var int */
const IMG_FILTER_SMOOTH = 10;

/** @var int */
const IMG_FILTER_PIXELATE = 11;

/** @var int */
const IMG_FILTER_SCATTER = 12;

/** @var string */
const GD_VERSION = '2.3.3';

/** @var int */
const GD_MAJOR_VERSION = 2;

/** @var int */
const GD_MINOR_VERSION = 3;

/** @var int */
const GD_RELEASE_VERSION = 3;

/** @var string */
const GD_EXTRA_VERSION = '';

/** @var int */
const PNG_NO_FILTER = 0;

/** @var int */
const PNG_FILTER_NONE = 8;

/** @var int */
const PNG_FILTER_SUB = 16;

/** @var int */
const PNG_FILTER_UP = 32;

/** @var int */
const PNG_FILTER_AVG = 64;

/** @var int */
const PNG_FILTER_PAETH = 128;

/** @var int */
const PNG_ALL_FILTERS = 248;

#[Mago\NotCloneable]
final class GdImage
{
    private function __construct() {}
}

#[Mago\AvailableSince(80100)]
#[Mago\NotCloneable]
final class GdFont
{
    private function __construct() {}
}

function gd_info(): array {}

#[Mago\AvailableUntil(80099)]
function imageloadfont(string $filename): int|false {}

#[Mago\AvailableSince(80100)]
function imageloadfont(string $filename): GdFont|false {}

function imagesetstyle(GdImage $image, array $style): bool {}

/**
 * @psalm-ignore-falsable-return
 */
function imagecreatetruecolor(int $width, int $height): GdImage|false {}

function imageistruecolor(GdImage $image): bool {}

function imagetruecolortopalette(GdImage $image, bool $dither, int $num_colors): bool {}

function imagepalettetotruecolor(GdImage $image): bool {}

#[Mago\AvailableUntil(80499)]
function imagecolormatch(GdImage $image1, GdImage $image2): bool {}

#[Mago\AvailableSince(80500)]
function imagecolormatch(GdImage $image1, GdImage $image2): true {}

#[Mago\AvailableUntil(80499)]
function imagesetthickness(GdImage $image, int $thickness): bool {}

#[Mago\AvailableSince(80500)]
function imagesetthickness(GdImage $image, int $thickness): true {}

#[Mago\AvailableUntil(80499)]
function imagefilledellipse(GdImage $image, int $center_x, int $center_y, int $width, int $height, int $color): bool {}

#[Mago\AvailableSince(80500)]
function imagefilledellipse(GdImage $image, int $center_x, int $center_y, int $width, int $height, int $color): true {}

#[Mago\AvailableUntil(80499)]
function imagefilledarc(
    GdImage $image,
    int $center_x,
    int $center_y,
    int $width,
    int $height,
    int $start_angle,
    int $end_angle,
    int $color,
    int $style,
): bool {}

#[Mago\AvailableSince(80500)]
function imagefilledarc(
    GdImage $image,
    int $center_x,
    int $center_y,
    int $width,
    int $height,
    int $start_angle,
    int $end_angle,
    int $color,
    int $style,
): true {}

#[Mago\AvailableUntil(80499)]
function imagealphablending(GdImage $image, bool $enable): bool {}

#[Mago\AvailableSince(80500)]
function imagealphablending(GdImage $image, bool $enable): true {}

#[Mago\AvailableUntil(80499)]
function imagesavealpha(GdImage $image, bool $enable): bool {}

#[Mago\AvailableSince(80500)]
function imagesavealpha(GdImage $image, bool $enable): true {}

#[Mago\AvailableUntil(80499)]
function imagelayereffect(GdImage $image, int $effect): bool {}

#[Mago\AvailableSince(80500)]
function imagelayereffect(GdImage $image, int $effect): true {}

function imagecolorallocatealpha(GdImage $image, int $red, int $green, int $blue, int $alpha): int|false {}

function imagecolorresolvealpha(GdImage $image, int $red, int $green, int $blue, int $alpha): int {}

function imagecolorclosestalpha(GdImage $image, int $red, int $green, int $blue, int $alpha): int {}

function imagecolorexactalpha(GdImage $image, int $red, int $green, int $blue, int $alpha): int {}

#[Mago\AvailableUntil(80499)]
function imagecopyresampled(
    GdImage $dst_image,
    GdImage $src_image,
    int $dst_x,
    int $dst_y,
    int $src_x,
    int $src_y,
    int $dst_width,
    int $dst_height,
    int $src_width,
    int $src_height,
): bool {}

#[Mago\AvailableSince(80500)]
function imagecopyresampled(
    GdImage $dst_image,
    GdImage $src_image,
    int $dst_x,
    int $dst_y,
    int $src_x,
    int $src_y,
    int $dst_width,
    int $dst_height,
    int $src_width,
    int $src_height,
): true {}

/**
 * @psalm-ignore-falsable-return
 */
#[Mago\AvailableUntil(80299)]
function imagerotate(GdImage $image, float $angle, int $background_color, bool $ignore_transparent = false): GdImage|false {}

#[Mago\AvailableSince(80300)]
function imagerotate(GdImage $image, float $angle, int $background_color): GdImage|false {}

#[Mago\AvailableUntil(80499)]
function imagesettile(GdImage $image, GdImage $tile): bool {}

#[Mago\AvailableSince(80500)]
function imagesettile(GdImage $image, GdImage $tile): true {}

#[Mago\AvailableUntil(80499)]
function imagesetbrush(GdImage $image, GdImage $brush): bool {}

#[Mago\AvailableSince(80500)]
function imagesetbrush(GdImage $image, GdImage $brush): true {}

/**
 * @psalm-ignore-falsable-return
 */
function imagecreate(int $width, int $height): GdImage|false {}

function imagetypes(): int {}

/**
 * @psalm-ignore-falsable-return
 */
function imagecreatefromstring(string $data): GdImage|false {}

/**
 * @psalm-ignore-falsable-return
 */
#[Mago\AvailableSince(80100)]
function imagecreatefromavif(string $filename): GdImage|false {}

/**
 * @psalm-ignore-falsable-return
 */
function imagecreatefromgif(string $filename): GdImage|false {}

/**
 * @psalm-ignore-falsable-return
 */
function imagecreatefromjpeg(string $filename): GdImage|false {}

/**
 * @psalm-ignore-falsable-return
 */
function imagecreatefrompng(string $filename): GdImage|false {}

/**
 * @param string $filename
 * @return GdImage|false
 * @psalm-ignore-falsable-return
 */
function imagecreatefromwebp(string $filename): GdImage|false {}

/**
 * @psalm-ignore-falsable-return
 */
function imagecreatefromxbm(string $filename): GdImage|false {}

/**
 * @psalm-ignore-falsable-return
 */
function imagecreatefromwbmp(string $filename): GdImage|false {}

/**
 * @psalm-ignore-falsable-return
 */
function imagecreatefromgd(string $filename): GdImage|false {}

/**
 * @psalm-ignore-falsable-return
 */
function imagecreatefromgd2(string $filename): GdImage|false {}

/**
 * @psalm-ignore-falsable-return
 */
function imagecreatefromgd2part(string $filename, int $x, int $y, int $width, int $height): GdImage|false {}

/**
 * @psalm-ignore-falsable-return
 */
function imagecreatefrombmp(string $filename): GdImage|false {}

/**
 * @psalm-ignore-falsable-return
 */
function imagecreatefromtga(string $filename): GdImage|false {}

function imagexbm(GdImage $image, ?string $filename, ?int $foreground_color = null): bool {}

#[Mago\AvailableSince(80100)]
function imageavif(GdImage $image, $file = null, int $quality = -1, int $speed = -1): bool {}

function imagegif(GdImage $image, $file = null): bool {}

function imagepng(GdImage $image, $file = null, int $quality = -1, int $filters = -1): bool {}

function imagewebp(GdImage $image, $file = null, int $quality = -1): bool {}

function imagejpeg(GdImage $image, $file = null, int $quality = -1): bool {}

function imagewbmp(GdImage $image, $file = null, ?int $foreground_color = null): bool {}

function imagegd(GdImage $image, ?string $file = null): bool {}

function imagegd2(GdImage $image, ?string $file = null, int $chunk_size = 128, int $mode = 1): bool {}

function imagebmp(GdImage $image, $file = null, bool $compressed = true): bool {}

#[Mago\AvailableUntil(80499)]
#[Deprecated(since: '8.5', message: 'as it has no effect since PHP 8.0')]
function imagedestroy(GdImage $image): bool {}

#[Mago\AvailableSince(80500)]
#[Deprecated(since: '8.5', message: 'as it has no effect since PHP 8.0')]
function imagedestroy(GdImage $image): true {}

function imagecolorallocate(GdImage $image, int $red, int $green, int $blue): int|false {}

function imagepalettecopy(GdImage $dst, GdImage $src): void {}

function imagecolorat(GdImage $image, int $x, int $y): int|false {}

function imagecolorclosest(GdImage $image, int $red, int $green, int $blue): int {}

function imagecolorclosesthwb(GdImage $image, int $red, int $green, int $blue): int {}

#[Mago\AvailableUntil(80499)]
function imagecolordeallocate(GdImage $image, int $color): bool {}

#[Mago\AvailableSince(80500)]
function imagecolordeallocate(GdImage $image, int $color): true {}

function imagecolorresolve(GdImage $image, int $red, int $green, int $blue): int {}

function imagecolorexact(GdImage $image, int $red, int $green, int $blue): int {}

#[Mago\AvailableUntil(80199)]
function imagecolorset(GdImage $image, int $color, int $red, int $green, int $blue, int $alpha = 0): bool|null {}

#[Mago\AvailableSince(80200)]
function imagecolorset(GdImage $image, int $color, int $red, int $green, int $blue, int $alpha = 0): ?false {}

function imagecolorsforindex(GdImage $image, int $color): array {}

#[Mago\AvailableUntil(80499)]
function imagegammacorrect(GdImage $image, float $input_gamma, float $output_gamma): bool {}

#[Mago\AvailableSince(80500)]
function imagegammacorrect(GdImage $image, float $input_gamma, float $output_gamma): true {}

#[Mago\AvailableUntil(80499)]
function imagesetpixel(GdImage $image, int $x, int $y, int $color): bool {}

#[Mago\AvailableSince(80500)]
function imagesetpixel(GdImage $image, int $x, int $y, int $color): true {}

#[Mago\AvailableUntil(80499)]
function imageline(GdImage $image, int $x1, int $y1, int $x2, int $y2, int $color): bool {}

#[Mago\AvailableSince(80500)]
function imageline(GdImage $image, int $x1, int $y1, int $x2, int $y2, int $color): true {}

#[Mago\AvailableUntil(80499)]
function imagedashedline(GdImage $image, int $x1, int $y1, int $x2, int $y2, int $color): bool {}

#[Mago\AvailableSince(80500)]
function imagedashedline(GdImage $image, int $x1, int $y1, int $x2, int $y2, int $color): true {}

#[Mago\AvailableUntil(80499)]
function imagerectangle(GdImage $image, int $x1, int $y1, int $x2, int $y2, int $color): bool {}

#[Mago\AvailableSince(80500)]
function imagerectangle(GdImage $image, int $x1, int $y1, int $x2, int $y2, int $color): true {}

#[Mago\AvailableUntil(80499)]
function imagefilledrectangle(GdImage $image, int $x1, int $y1, int $x2, int $y2, int $color): bool {}

#[Mago\AvailableSince(80500)]
function imagefilledrectangle(GdImage $image, int $x1, int $y1, int $x2, int $y2, int $color): true {}

#[Mago\AvailableUntil(80499)]
function imagearc(
    GdImage $image,
    int $center_x,
    int $center_y,
    int $width,
    int $height,
    int $start_angle,
    int $end_angle,
    int $color,
): bool {}

#[Mago\AvailableSince(80500)]
function imagearc(
    GdImage $image,
    int $center_x,
    int $center_y,
    int $width,
    int $height,
    int $start_angle,
    int $end_angle,
    int $color,
): true {}

#[Mago\AvailableUntil(80499)]
function imageellipse(GdImage $image, int $center_x, int $center_y, int $width, int $height, int $color): bool {}

#[Mago\AvailableSince(80500)]
function imageellipse(GdImage $image, int $center_x, int $center_y, int $width, int $height, int $color): true {}

#[Mago\AvailableUntil(80499)]
function imagefilltoborder(GdImage $image, int $x, int $y, int $border_color, int $color): bool {}

#[Mago\AvailableSince(80500)]
function imagefilltoborder(GdImage $image, int $x, int $y, int $border_color, int $color): true {}

#[Mago\AvailableUntil(80499)]
function imagefill(GdImage $image, int $x, int $y, int $color): bool {}

#[Mago\AvailableSince(80500)]
function imagefill(GdImage $image, int $x, int $y, int $color): true {}

function imagecolorstotal(GdImage $image): int {}

function imagecolortransparent(GdImage $image, ?int $color = null): int {}

function imageinterlace(GdImage $image, ?bool $enable = null): bool {}

function imagepolygon(GdImage $image, array $points, int $num_points_or_color, ?int $color = null): bool {}

function imageopenpolygon(GdImage $image, array $points, int $num_points_or_color, ?int $color = null): bool {}

function imagefilledpolygon(GdImage $image, array $points, int $num_points_or_color, ?int $color = null): bool {}

#[Mago\AvailableUntil(80099)]
function imagefontwidth(int $font): int {}

#[Mago\AvailableSince(80100)]
function imagefontwidth(GdFont|int $font): int {}

#[Mago\AvailableUntil(80099)]
function imagefontheight(int $font): int {}

#[Mago\AvailableSince(80100)]
function imagefontheight(GdFont|int $font): int {}

#[Mago\AvailableUntil(80099)]
function imagechar(GdImage $image, int $font, int $x, int $y, string $char, int $color): bool {}

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80499)]
function imagechar(GdImage $image, GdFont|int $font, int $x, int $y, string $char, int $color): bool {}

#[Mago\AvailableSince(80500)]
function imagechar(GdImage $image, GdFont|int $font, int $x, int $y, string $char, int $color): true {}

#[Mago\AvailableUntil(80099)]
function imagecharup(GdImage $image, int $font, int $x, int $y, string $char, int $color): bool {}

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80499)]
function imagecharup(GdImage $image, GdFont|int $font, int $x, int $y, string $char, int $color): bool {}

#[Mago\AvailableSince(80500)]
function imagecharup(GdImage $image, GdFont|int $font, int $x, int $y, string $char, int $color): true {}

#[Mago\AvailableUntil(80099)]
function imagestring(GdImage $image, int $font, int $x, int $y, string $string, int $color): bool {}

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80499)]
function imagestring(GdImage $image, GdFont|int $font, int $x, int $y, string $string, int $color): bool {}

#[Mago\AvailableSince(80500)]
function imagestring(GdImage $image, GdFont|int $font, int $x, int $y, string $string, int $color): true {}

#[Mago\AvailableUntil(80099)]
function imagestringup(GdImage $image, int $font, int $x, int $y, string $string, int $color): bool {}

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80499)]
function imagestringup(GdImage $image, GdFont|int $font, int $x, int $y, string $string, int $color): bool {}

#[Mago\AvailableSince(80500)]
function imagestringup(GdImage $image, GdFont|int $font, int $x, int $y, string $string, int $color): true {}

#[Mago\AvailableUntil(80499)]
function imagecopy(
    GdImage $dst_image,
    GdImage $src_image,
    int $dst_x,
    int $dst_y,
    int $src_x,
    int $src_y,
    int $src_width,
    int $src_height,
): bool {}

#[Mago\AvailableSince(80500)]
function imagecopy(
    GdImage $dst_image,
    GdImage $src_image,
    int $dst_x,
    int $dst_y,
    int $src_x,
    int $src_y,
    int $src_width,
    int $src_height,
): true {}

#[Mago\AvailableUntil(80499)]
function imagecopymerge(
    GdImage $dst_image,
    GdImage $src_image,
    int $dst_x,
    int $dst_y,
    int $src_x,
    int $src_y,
    int $src_width,
    int $src_height,
    int $pct,
): bool {}

#[Mago\AvailableSince(80500)]
function imagecopymerge(
    GdImage $dst_image,
    GdImage $src_image,
    int $dst_x,
    int $dst_y,
    int $src_x,
    int $src_y,
    int $src_width,
    int $src_height,
    int $pct,
): true {}

#[Mago\AvailableUntil(80499)]
function imagecopymergegray(
    GdImage $dst_image,
    GdImage $src_image,
    int $dst_x,
    int $dst_y,
    int $src_x,
    int $src_y,
    int $src_width,
    int $src_height,
    int $pct,
): bool {}

#[Mago\AvailableSince(80500)]
function imagecopymergegray(
    GdImage $dst_image,
    GdImage $src_image,
    int $dst_x,
    int $dst_y,
    int $src_x,
    int $src_y,
    int $src_width,
    int $src_height,
    int $pct,
): true {}

#[Mago\AvailableUntil(80499)]
function imagecopyresized(
    GdImage $dst_image,
    GdImage $src_image,
    int $dst_x,
    int $dst_y,
    int $src_x,
    int $src_y,
    int $dst_width,
    int $dst_height,
    int $src_width,
    int $src_height,
): bool {}

#[Mago\AvailableSince(80500)]
function imagecopyresized(
    GdImage $dst_image,
    GdImage $src_image,
    int $dst_x,
    int $dst_y,
    int $src_x,
    int $src_y,
    int $dst_width,
    int $dst_height,
    int $src_width,
    int $src_height,
): true {}

function imagesx(GdImage $image): int {}

function imagesy(GdImage $image): int {}

#[Mago\AvailableUntil(80499)]
function imagesetclip(GdImage $image, int $x1, int $y1, int $x2, int $y2): bool {}

#[Mago\AvailableSince(80500)]
function imagesetclip(GdImage $image, int $x1, int $y1, int $x2, int $y2): true {}

function imagegetclip(GdImage $image): array {}

function imageftbbox(
    float $size,
    float $angle,
    string $font_filename,
    string $string,
    array $options = [],
): array|false {}

function imagefttext(
    GdImage $image,
    float $size,
    float $angle,
    int $x,
    int $y,
    int $color,
    string $font_filename,
    string $text,
    array $options = [],
): array|false {}

function imagettfbbox(
    float $size,
    float $angle,
    string $font_filename,
    string $string,
    array $options = [],
): array|false {}

function imagettftext(
    GdImage $image,
    float $size,
    float $angle,
    int $x,
    int $y,
    int $color,
    string $font_filename,
    string $text,
    array $options = [],
): array|false {}

function imagefilter(GdImage $image, int $filter, ...$args): bool {}

function imageconvolution(GdImage $image, array $matrix, float $divisor, float $offset): bool {}

#[Mago\AvailableUntil(80499)]
function imageflip(GdImage $image, int $mode): bool {}

#[Mago\AvailableSince(80500)]
function imageflip(GdImage $image, int $mode): true {}

#[Mago\AvailableUntil(80499)]
function imageantialias(GdImage $image, bool $enable): bool {}

#[Mago\AvailableSince(80500)]
function imageantialias(GdImage $image, bool $enable): true {}

/**
 * @psalm-ignore-falsable-return
 */
function imagecrop(GdImage $image, array $rectangle): GdImage|false {}

/**
 * @psalm-ignore-falsable-return
 */
function imagecropauto(GdImage $image, int $mode = 0, float $threshold = 0.5, int $color = -1): GdImage|false {}

/**
 * @psalm-ignore-falsable-return
 */
function imagescale(GdImage $image, int $width, int $height = -1, int $mode = 3): GdImage|false {}

/**
 * @psalm-ignore-falsable-return
 */
function imageaffine(GdImage $image, array $affine, ?array $clip = null): GdImage|false {}

#[Mago\AvailableUntil(80599)]
function imageaffinematrixget(int $type, $options): array|false {}

#[Mago\AvailableSince(80600)]
function imageaffinematrixget(int $type, array|float $options): array|false {}

function imageaffinematrixconcat(array $matrix1, array $matrix2): array|false {}

function imagegetinterpolation(GdImage $image): int {}

function imagesetinterpolation(GdImage $image, int $method = 3): bool {}

#[Mago\AvailableUntil(80499)]
function imageresolution(GdImage $image, ?int $resolution_x = null, ?int $resolution_y = null): array|bool {}

#[Mago\AvailableSince(80500)]
function imageresolution(GdImage $image, ?int $resolution_x = null, ?int $resolution_y = null): array|true {}
