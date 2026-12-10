<?php

#[Mago\AvailableSince(80000)]
class PhpToken implements Stringable
{
    public int $id;

    public string $text;

    public int $line;

    public int $pos;

    final public function __construct(int $id, string $text, int $line = -1, int $pos = -1) {}

    /**
     * @return string|null
     */
    public function getTokenName(): ?string {}

    /**
     * @return list<PhpToken>
     */
    #[Mago\AvailableSince(80000)]
    public static function tokenize(string $code, int $flags = 0): array {}

    /**
     * @param int|string|array $kind
     */
    public function is($kind): bool {}

    public function isIgnorable(): bool {}

    public function __toString(): string {}
}

/**
 * @return list<array{int, non-empty-string, int}|non-empty-string>
 *
 * @pure
 */
function token_get_all(string $code, int $flags = 0): array {}

/**
 * @return non-empty-string
 */
function token_name(int $id): string {}

const TOKEN_PARSE = 1;

const T_REQUIRE_ONCE = 276;

const T_REQUIRE = 275;

const T_EVAL = 274;

const T_INCLUDE_ONCE = 273;

const T_INCLUDE = 272;

const T_LOGICAL_OR = 277;

const T_LOGICAL_XOR = 278;

const T_LOGICAL_AND = 279;

const T_PRINT = 280;

const T_YIELD = 281;

#[Mago\AvailableUntil(80099)]
const T_DOUBLE_ARROW = 384;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_DOUBLE_ARROW = 386;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80499)]
const T_DOUBLE_ARROW = 390;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80099)]
const T_DOUBLE_ARROW = 384;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80399)]
const T_DOUBLE_ARROW = 386;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80499)]
const T_DOUBLE_ARROW = 390;

#[Mago\AvailableSince(80500)]
const T_DOUBLE_ARROW = 391;

const T_YIELD_FROM = 282;

#[Mago\AvailableUntil(80099)]
const T_POW_EQUAL = 400;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_POW_EQUAL = 402;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80499)]
const T_POW_EQUAL = 406;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80099)]
const T_POW_EQUAL = 400;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80399)]
const T_POW_EQUAL = 402;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80499)]
const T_POW_EQUAL = 406;

#[Mago\AvailableSince(80500)]
const T_POW_EQUAL = 407;

#[Mago\AvailableUntil(80099)]
const T_SR_EQUAL = 360;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_SR_EQUAL = 362;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80099)]
const T_SR_EQUAL = 360;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80399)]
const T_SR_EQUAL = 362;

#[Mago\AvailableSince(80400)]
const T_SR_EQUAL = 366;

#[Mago\AvailableUntil(80099)]
const T_SL_EQUAL = 359;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_SL_EQUAL = 361;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80099)]
const T_SL_EQUAL = 359;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80399)]
const T_SL_EQUAL = 361;

#[Mago\AvailableSince(80400)]
const T_SL_EQUAL = 365;

#[Mago\AvailableUntil(80099)]
const T_XOR_EQUAL = 358;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_XOR_EQUAL = 360;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80099)]
const T_XOR_EQUAL = 358;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80399)]
const T_XOR_EQUAL = 360;

#[Mago\AvailableSince(80400)]
const T_XOR_EQUAL = 364;

#[Mago\AvailableUntil(80099)]
const T_OR_EQUAL = 357;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_OR_EQUAL = 359;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80099)]
const T_OR_EQUAL = 357;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80399)]
const T_OR_EQUAL = 359;

#[Mago\AvailableSince(80400)]
const T_OR_EQUAL = 363;

#[Mago\AvailableUntil(80099)]
const T_AND_EQUAL = 356;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_AND_EQUAL = 358;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80099)]
const T_AND_EQUAL = 356;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80399)]
const T_AND_EQUAL = 358;

#[Mago\AvailableSince(80400)]
const T_AND_EQUAL = 362;

#[Mago\AvailableUntil(80099)]
const T_MOD_EQUAL = 355;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_MOD_EQUAL = 357;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80099)]
const T_MOD_EQUAL = 355;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80399)]
const T_MOD_EQUAL = 357;

#[Mago\AvailableSince(80400)]
const T_MOD_EQUAL = 361;

#[Mago\AvailableUntil(80099)]
const T_CONCAT_EQUAL = 354;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_CONCAT_EQUAL = 356;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80099)]
const T_CONCAT_EQUAL = 354;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80399)]
const T_CONCAT_EQUAL = 356;

#[Mago\AvailableSince(80400)]
const T_CONCAT_EQUAL = 360;

#[Mago\AvailableUntil(80099)]
const T_DIV_EQUAL = 353;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_DIV_EQUAL = 355;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80099)]
const T_DIV_EQUAL = 353;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80399)]
const T_DIV_EQUAL = 355;

#[Mago\AvailableSince(80400)]
const T_DIV_EQUAL = 359;

#[Mago\AvailableUntil(80099)]
const T_MUL_EQUAL = 352;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_MUL_EQUAL = 354;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80099)]
const T_MUL_EQUAL = 352;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80399)]
const T_MUL_EQUAL = 354;

#[Mago\AvailableSince(80400)]
const T_MUL_EQUAL = 358;

#[Mago\AvailableUntil(80099)]
const T_MINUS_EQUAL = 351;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_MINUS_EQUAL = 353;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80099)]
const T_MINUS_EQUAL = 351;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80399)]
const T_MINUS_EQUAL = 353;

#[Mago\AvailableSince(80400)]
const T_MINUS_EQUAL = 357;

#[Mago\AvailableUntil(80099)]
const T_PLUS_EQUAL = 350;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_PLUS_EQUAL = 352;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80099)]
const T_PLUS_EQUAL = 350;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80399)]
const T_PLUS_EQUAL = 352;

#[Mago\AvailableSince(80400)]
const T_PLUS_EQUAL = 356;

#[Mago\AvailableUntil(80099)]
const T_COALESCE_EQUAL = 361;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_COALESCE_EQUAL = 363;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80099)]
const T_COALESCE_EQUAL = 361;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80399)]
const T_COALESCE_EQUAL = 363;

#[Mago\AvailableSince(80400)]
const T_COALESCE_EQUAL = 367;

#[Mago\AvailableUntil(80099)]
const T_COALESCE = 398;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_COALESCE = 400;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80499)]
const T_COALESCE = 404;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80099)]
const T_COALESCE = 398;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80399)]
const T_COALESCE = 400;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80499)]
const T_COALESCE = 404;

#[Mago\AvailableSince(80500)]
const T_COALESCE = 405;

#[Mago\AvailableUntil(80099)]
const T_BOOLEAN_OR = 362;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_BOOLEAN_OR = 364;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80099)]
const T_BOOLEAN_OR = 362;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80399)]
const T_BOOLEAN_OR = 364;

#[Mago\AvailableSince(80400)]
const T_BOOLEAN_OR = 368;

#[Mago\AvailableUntil(80099)]
const T_BOOLEAN_AND = 363;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_BOOLEAN_AND = 365;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80099)]
const T_BOOLEAN_AND = 363;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80399)]
const T_BOOLEAN_AND = 365;

#[Mago\AvailableSince(80400)]
const T_BOOLEAN_AND = 369;

#[Mago\AvailableUntil(80099)]
const T_SPACESHIP = 370;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_SPACESHIP = 372;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80099)]
const T_SPACESHIP = 370;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80399)]
const T_SPACESHIP = 372;

#[Mago\AvailableSince(80400)]
const T_SPACESHIP = 376;

#[Mago\AvailableUntil(80099)]
const T_IS_NOT_IDENTICAL = 367;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_IS_NOT_IDENTICAL = 369;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80099)]
const T_IS_NOT_IDENTICAL = 367;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80399)]
const T_IS_NOT_IDENTICAL = 369;

#[Mago\AvailableSince(80400)]
const T_IS_NOT_IDENTICAL = 373;

#[Mago\AvailableUntil(80099)]
const T_IS_IDENTICAL = 366;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_IS_IDENTICAL = 368;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80099)]
const T_IS_IDENTICAL = 366;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80399)]
const T_IS_IDENTICAL = 368;

#[Mago\AvailableSince(80400)]
const T_IS_IDENTICAL = 372;

#[Mago\AvailableUntil(80099)]
const T_IS_NOT_EQUAL = 365;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_IS_NOT_EQUAL = 367;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80099)]
const T_IS_NOT_EQUAL = 365;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80399)]
const T_IS_NOT_EQUAL = 367;

#[Mago\AvailableSince(80400)]
const T_IS_NOT_EQUAL = 371;

#[Mago\AvailableUntil(80099)]
const T_IS_EQUAL = 364;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_IS_EQUAL = 366;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80099)]
const T_IS_EQUAL = 364;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80399)]
const T_IS_EQUAL = 366;

#[Mago\AvailableSince(80400)]
const T_IS_EQUAL = 370;

#[Mago\AvailableUntil(80099)]
const T_IS_GREATER_OR_EQUAL = 369;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_IS_GREATER_OR_EQUAL = 371;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80099)]
const T_IS_GREATER_OR_EQUAL = 369;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80399)]
const T_IS_GREATER_OR_EQUAL = 371;

#[Mago\AvailableSince(80400)]
const T_IS_GREATER_OR_EQUAL = 375;

#[Mago\AvailableUntil(80099)]
const T_IS_SMALLER_OR_EQUAL = 368;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_IS_SMALLER_OR_EQUAL = 370;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80099)]
const T_IS_SMALLER_OR_EQUAL = 368;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80399)]
const T_IS_SMALLER_OR_EQUAL = 370;

#[Mago\AvailableSince(80400)]
const T_IS_SMALLER_OR_EQUAL = 374;

#[Mago\AvailableUntil(80099)]
const T_SR = 372;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_SR = 374;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80099)]
const T_SR = 372;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80399)]
const T_SR = 374;

#[Mago\AvailableSince(80400)]
const T_SR = 378;

#[Mago\AvailableUntil(80099)]
const T_SL = 371;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_SL = 373;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80099)]
const T_SL = 371;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80399)]
const T_SL = 373;

#[Mago\AvailableSince(80400)]
const T_SL = 377;

const T_INSTANCEOF = 283;

#[Mago\AvailableUntil(80099)]
const T_UNSET_CAST = 381;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_UNSET_CAST = 383;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80099)]
const T_UNSET_CAST = 381;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80399)]
const T_UNSET_CAST = 383;

#[Mago\AvailableSince(80400)]
const T_UNSET_CAST = 387;

#[Mago\AvailableUntil(80099)]
const T_BOOL_CAST = 380;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_BOOL_CAST = 382;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80099)]
const T_BOOL_CAST = 380;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80399)]
const T_BOOL_CAST = 382;

#[Mago\AvailableSince(80400)]
const T_BOOL_CAST = 386;

#[Mago\AvailableUntil(80099)]
const T_OBJECT_CAST = 379;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_OBJECT_CAST = 381;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80099)]
const T_OBJECT_CAST = 379;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80399)]
const T_OBJECT_CAST = 381;

#[Mago\AvailableSince(80400)]
const T_OBJECT_CAST = 385;

#[Mago\AvailableUntil(80099)]
const T_ARRAY_CAST = 378;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_ARRAY_CAST = 380;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80099)]
const T_ARRAY_CAST = 378;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80399)]
const T_ARRAY_CAST = 380;

#[Mago\AvailableSince(80400)]
const T_ARRAY_CAST = 384;

#[Mago\AvailableUntil(80099)]
const T_STRING_CAST = 377;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_STRING_CAST = 379;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80099)]
const T_STRING_CAST = 377;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80399)]
const T_STRING_CAST = 379;

#[Mago\AvailableSince(80400)]
const T_STRING_CAST = 383;

#[Mago\AvailableUntil(80099)]
const T_DOUBLE_CAST = 376;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_DOUBLE_CAST = 378;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80099)]
const T_DOUBLE_CAST = 376;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80399)]
const T_DOUBLE_CAST = 378;

#[Mago\AvailableSince(80400)]
const T_DOUBLE_CAST = 382;

#[Mago\AvailableUntil(80099)]
const T_INT_CAST = 375;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_INT_CAST = 377;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80099)]
const T_INT_CAST = 375;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80399)]
const T_INT_CAST = 377;

#[Mago\AvailableSince(80400)]
const T_INT_CAST = 381;

#[Mago\AvailableUntil(80099)]
const T_DEC = 374;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_DEC = 376;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80099)]
const T_DEC = 374;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80399)]
const T_DEC = 376;

#[Mago\AvailableSince(80400)]
const T_DEC = 380;

#[Mago\AvailableUntil(80099)]
const T_INC = 373;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_INC = 375;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80099)]
const T_INC = 373;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80399)]
const T_INC = 375;

#[Mago\AvailableSince(80400)]
const T_INC = 379;

#[Mago\AvailableUntil(80099)]
const T_POW = 399;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_POW = 401;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80499)]
const T_POW = 405;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80099)]
const T_POW = 399;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80399)]
const T_POW = 401;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80499)]
const T_POW = 405;

#[Mago\AvailableSince(80500)]
const T_POW = 406;

const T_CLONE = 285;

const T_NEW = 284;

const T_ELSEIF = 288;

const T_ELSE = 289;

const T_ENDIF = 290;

const T_PUBLIC = 326;

const T_PROTECTED = 325;

const T_PRIVATE = 324;

const T_FINAL = 323;

const T_ABSTRACT = 322;

const T_STATIC = 321;

const T_LNUMBER = 260;

const T_DNUMBER = 261;

const T_STRING = 262;

const T_VARIABLE = 266;

const T_INLINE_HTML = 267;

const T_ENCAPSED_AND_WHITESPACE = 268;

const T_CONSTANT_ENCAPSED_STRING = 269;

const T_STRING_VARNAME = 270;

const T_NUM_STRING = 271;

const T_EXIT = 286;

const T_IF = 287;

const T_ECHO = 291;

const T_DO = 292;

const T_WHILE = 293;

const T_ENDWHILE = 294;

const T_FOR = 295;

const T_ENDFOR = 296;

const T_FOREACH = 297;

const T_ENDFOREACH = 298;

const T_DECLARE = 299;

const T_ENDDECLARE = 300;

const T_AS = 301;

const T_SWITCH = 302;

const T_ENDSWITCH = 303;

const T_CASE = 304;

const T_DEFAULT = 305;

const T_MATCH = 306;

const T_BREAK = 307;

const T_CONTINUE = 308;

const T_GOTO = 309;

const T_FUNCTION = 310;

const T_CONST = 312;

const T_RETURN = 313;

const T_TRY = 314;

const T_CATCH = 315;

const T_FINALLY = 316;

const T_THROW = 317;

const T_USE = 318;

const T_INSTEADOF = 319;

const T_GLOBAL = 320;

#[Mago\AvailableUntil(80099)]
const T_VAR = 327;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_VAR = 328;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80099)]
const T_VAR = 327;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80399)]
const T_VAR = 328;

#[Mago\AvailableSince(80400)]
const T_VAR = 331;

#[Mago\AvailableUntil(80099)]
const T_UNSET = 328;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_UNSET = 329;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80099)]
const T_UNSET = 328;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80399)]
const T_UNSET = 329;

#[Mago\AvailableSince(80400)]
const T_UNSET = 332;

#[Mago\AvailableUntil(80099)]
const T_ISSET = 329;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_ISSET = 330;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80099)]
const T_ISSET = 329;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80399)]
const T_ISSET = 330;

#[Mago\AvailableSince(80400)]
const T_ISSET = 333;

#[Mago\AvailableUntil(80099)]
const T_EMPTY = 330;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_EMPTY = 331;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80099)]
const T_EMPTY = 330;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80399)]
const T_EMPTY = 331;

#[Mago\AvailableSince(80400)]
const T_EMPTY = 334;

#[Mago\AvailableUntil(80099)]
const T_HALT_COMPILER = 331;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_HALT_COMPILER = 332;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80099)]
const T_HALT_COMPILER = 331;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80399)]
const T_HALT_COMPILER = 332;

#[Mago\AvailableSince(80400)]
const T_HALT_COMPILER = 335;

#[Mago\AvailableUntil(80099)]
const T_CLASS = 332;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_CLASS = 333;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80099)]
const T_CLASS = 332;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80399)]
const T_CLASS = 333;

#[Mago\AvailableSince(80400)]
const T_CLASS = 336;

#[Mago\AvailableUntil(80099)]
const T_TRAIT = 333;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_TRAIT = 334;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80099)]
const T_TRAIT = 333;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80399)]
const T_TRAIT = 334;

#[Mago\AvailableSince(80400)]
const T_TRAIT = 337;

#[Mago\AvailableUntil(80099)]
const T_INTERFACE = 334;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_INTERFACE = 335;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80099)]
const T_INTERFACE = 334;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80399)]
const T_INTERFACE = 335;

#[Mago\AvailableSince(80400)]
const T_INTERFACE = 338;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_ENUM = 336;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80399)]
const T_ENUM = 336;

#[Mago\AvailableSince(80400)]
const T_ENUM = 339;

#[Mago\AvailableUntil(80099)]
const T_EXTENDS = 335;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_EXTENDS = 337;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80099)]
const T_EXTENDS = 335;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80399)]
const T_EXTENDS = 337;

#[Mago\AvailableSince(80400)]
const T_EXTENDS = 340;

#[Mago\AvailableUntil(80099)]
const T_IMPLEMENTS = 336;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_IMPLEMENTS = 338;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80099)]
const T_IMPLEMENTS = 336;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80399)]
const T_IMPLEMENTS = 338;

#[Mago\AvailableSince(80400)]
const T_IMPLEMENTS = 341;

#[Mago\AvailableUntil(80099)]
const T_OBJECT_OPERATOR = 382;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_OBJECT_OPERATOR = 384;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80499)]
const T_OBJECT_OPERATOR = 388;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80099)]
const T_OBJECT_OPERATOR = 382;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80399)]
const T_OBJECT_OPERATOR = 384;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80499)]
const T_OBJECT_OPERATOR = 388;

#[Mago\AvailableSince(80500)]
const T_OBJECT_OPERATOR = 389;

#[Mago\AvailableUntil(80099)]
const T_LIST = 338;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_LIST = 340;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80099)]
const T_LIST = 338;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80399)]
const T_LIST = 340;

#[Mago\AvailableSince(80400)]
const T_LIST = 343;

#[Mago\AvailableUntil(80099)]
const T_ARRAY = 339;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_ARRAY = 341;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80099)]
const T_ARRAY = 339;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80399)]
const T_ARRAY = 341;

#[Mago\AvailableSince(80400)]
const T_ARRAY = 344;

#[Mago\AvailableUntil(80099)]
const T_CALLABLE = 340;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_CALLABLE = 342;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80099)]
const T_CALLABLE = 340;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80399)]
const T_CALLABLE = 342;

#[Mago\AvailableSince(80400)]
const T_CALLABLE = 345;

#[Mago\AvailableUntil(80099)]
const T_LINE = 341;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_LINE = 343;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80099)]
const T_LINE = 341;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80399)]
const T_LINE = 343;

#[Mago\AvailableSince(80400)]
const T_LINE = 346;

#[Mago\AvailableUntil(80099)]
const T_FILE = 342;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_FILE = 344;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80099)]
const T_FILE = 342;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80399)]
const T_FILE = 344;

#[Mago\AvailableSince(80400)]
const T_FILE = 347;

#[Mago\AvailableUntil(80099)]
const T_DIR = 343;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_DIR = 345;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80099)]
const T_DIR = 343;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80399)]
const T_DIR = 345;

#[Mago\AvailableSince(80400)]
const T_DIR = 348;

#[Mago\AvailableUntil(80099)]
const T_CLASS_C = 344;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_CLASS_C = 346;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80099)]
const T_CLASS_C = 344;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80399)]
const T_CLASS_C = 346;

#[Mago\AvailableSince(80400)]
const T_CLASS_C = 349;

#[Mago\AvailableUntil(80099)]
const T_TRAIT_C = 345;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_TRAIT_C = 347;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80099)]
const T_TRAIT_C = 345;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80399)]
const T_TRAIT_C = 347;

#[Mago\AvailableSince(80400)]
const T_TRAIT_C = 350;

#[Mago\AvailableUntil(80099)]
const T_METHOD_C = 346;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_METHOD_C = 348;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80099)]
const T_METHOD_C = 346;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80399)]
const T_METHOD_C = 348;

#[Mago\AvailableSince(80400)]
const T_METHOD_C = 351;

#[Mago\AvailableUntil(80099)]
const T_FUNC_C = 347;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_FUNC_C = 349;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80099)]
const T_FUNC_C = 347;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80399)]
const T_FUNC_C = 349;

#[Mago\AvailableSince(80400)]
const T_FUNC_C = 352;

#[Mago\AvailableUntil(80099)]
const T_NS_C = 348;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_NS_C = 350;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80099)]
const T_NS_C = 348;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80399)]
const T_NS_C = 350;

#[Mago\AvailableSince(80400)]
const T_NS_C = 354;

#[Mago\AvailableSince(80400)]
const T_PROPERTY_C = 353;

#[Mago\AvailableUntil(80099)]
const T_ATTRIBUTE = 349;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_ATTRIBUTE = 351;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80099)]
const T_ATTRIBUTE = 349;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80399)]
const T_ATTRIBUTE = 351;

#[Mago\AvailableSince(80400)]
const T_ATTRIBUTE = 355;

#[Mago\AvailableUntil(80099)]
const T_COMMENT = 385;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_COMMENT = 387;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80499)]
const T_COMMENT = 391;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80099)]
const T_COMMENT = 385;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80399)]
const T_COMMENT = 387;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80499)]
const T_COMMENT = 391;

#[Mago\AvailableSince(80500)]
const T_COMMENT = 392;

#[Mago\AvailableUntil(80099)]
const T_DOC_COMMENT = 386;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_DOC_COMMENT = 388;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80499)]
const T_DOC_COMMENT = 392;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80099)]
const T_DOC_COMMENT = 386;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80399)]
const T_DOC_COMMENT = 388;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80499)]
const T_DOC_COMMENT = 392;

#[Mago\AvailableSince(80500)]
const T_DOC_COMMENT = 393;

#[Mago\AvailableUntil(80099)]
const T_OPEN_TAG = 387;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_OPEN_TAG = 389;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80499)]
const T_OPEN_TAG = 393;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80099)]
const T_OPEN_TAG = 387;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80399)]
const T_OPEN_TAG = 389;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80499)]
const T_OPEN_TAG = 393;

#[Mago\AvailableSince(80500)]
const T_OPEN_TAG = 394;

#[Mago\AvailableUntil(80099)]
const T_OPEN_TAG_WITH_ECHO = 388;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_OPEN_TAG_WITH_ECHO = 390;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80499)]
const T_OPEN_TAG_WITH_ECHO = 394;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80099)]
const T_OPEN_TAG_WITH_ECHO = 388;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80399)]
const T_OPEN_TAG_WITH_ECHO = 390;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80499)]
const T_OPEN_TAG_WITH_ECHO = 394;

#[Mago\AvailableSince(80500)]
const T_OPEN_TAG_WITH_ECHO = 395;

#[Mago\AvailableUntil(80099)]
const T_CLOSE_TAG = 389;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_CLOSE_TAG = 391;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80499)]
const T_CLOSE_TAG = 395;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80099)]
const T_CLOSE_TAG = 389;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80399)]
const T_CLOSE_TAG = 391;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80499)]
const T_CLOSE_TAG = 395;

#[Mago\AvailableSince(80500)]
const T_CLOSE_TAG = 396;

#[Mago\AvailableUntil(80099)]
const T_WHITESPACE = 390;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_WHITESPACE = 392;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80499)]
const T_WHITESPACE = 396;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80099)]
const T_WHITESPACE = 390;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80399)]
const T_WHITESPACE = 392;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80499)]
const T_WHITESPACE = 396;

#[Mago\AvailableSince(80500)]
const T_WHITESPACE = 397;

#[Mago\AvailableUntil(80099)]
const T_START_HEREDOC = 391;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_START_HEREDOC = 393;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80499)]
const T_START_HEREDOC = 397;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80099)]
const T_START_HEREDOC = 391;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80399)]
const T_START_HEREDOC = 393;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80499)]
const T_START_HEREDOC = 397;

#[Mago\AvailableSince(80500)]
const T_START_HEREDOC = 398;

#[Mago\AvailableUntil(80099)]
const T_END_HEREDOC = 392;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_END_HEREDOC = 394;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80499)]
const T_END_HEREDOC = 398;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80099)]
const T_END_HEREDOC = 392;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80399)]
const T_END_HEREDOC = 394;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80499)]
const T_END_HEREDOC = 398;

#[Mago\AvailableSince(80500)]
const T_END_HEREDOC = 399;

#[Mago\AvailableUntil(80099)]
const T_DOLLAR_OPEN_CURLY_BRACES = 393;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_DOLLAR_OPEN_CURLY_BRACES = 395;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80499)]
const T_DOLLAR_OPEN_CURLY_BRACES = 399;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80099)]
const T_DOLLAR_OPEN_CURLY_BRACES = 393;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80399)]
const T_DOLLAR_OPEN_CURLY_BRACES = 395;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80499)]
const T_DOLLAR_OPEN_CURLY_BRACES = 399;

#[Mago\AvailableSince(80500)]
const T_DOLLAR_OPEN_CURLY_BRACES = 400;

#[Mago\AvailableUntil(80099)]
const T_CURLY_OPEN = 394;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_CURLY_OPEN = 396;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80499)]
const T_CURLY_OPEN = 400;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80099)]
const T_CURLY_OPEN = 394;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80399)]
const T_CURLY_OPEN = 396;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80499)]
const T_CURLY_OPEN = 400;

#[Mago\AvailableSince(80500)]
const T_CURLY_OPEN = 401;

#[Mago\AvailableUntil(80099)]
const T_PAAMAYIM_NEKUDOTAYIM = 395;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_PAAMAYIM_NEKUDOTAYIM = 397;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80499)]
const T_PAAMAYIM_NEKUDOTAYIM = 401;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80099)]
const T_PAAMAYIM_NEKUDOTAYIM = 395;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80399)]
const T_PAAMAYIM_NEKUDOTAYIM = 397;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80499)]
const T_PAAMAYIM_NEKUDOTAYIM = 401;

#[Mago\AvailableSince(80500)]
const T_PAAMAYIM_NEKUDOTAYIM = 402;

#[Mago\AvailableUntil(80099)]
const T_NAMESPACE = 337;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_NAMESPACE = 339;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80099)]
const T_NAMESPACE = 337;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80399)]
const T_NAMESPACE = 339;

#[Mago\AvailableSince(80400)]
const T_NAMESPACE = 342;

#[Mago\AvailableUntil(80099)]
const T_NS_SEPARATOR = 396;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_NS_SEPARATOR = 398;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80499)]
const T_NS_SEPARATOR = 402;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80099)]
const T_NS_SEPARATOR = 396;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80399)]
const T_NS_SEPARATOR = 398;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80499)]
const T_NS_SEPARATOR = 402;

#[Mago\AvailableSince(80500)]
const T_NS_SEPARATOR = 403;

#[Mago\AvailableUntil(80099)]
const T_ELLIPSIS = 397;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_ELLIPSIS = 399;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80499)]
const T_ELLIPSIS = 403;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80099)]
const T_ELLIPSIS = 397;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80399)]
const T_ELLIPSIS = 399;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80499)]
const T_ELLIPSIS = 403;

#[Mago\AvailableSince(80500)]
const T_ELLIPSIS = 404;

#[Mago\AvailableUntil(80099)]
const T_DOUBLE_COLON = 395;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_DOUBLE_COLON = 397;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80499)]
const T_DOUBLE_COLON = 401;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80099)]
const T_DOUBLE_COLON = 395;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80399)]
const T_DOUBLE_COLON = 397;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80499)]
const T_DOUBLE_COLON = 401;

#[Mago\AvailableSince(80500)]
const T_DOUBLE_COLON = 402;

const T_FN = 311;

#[Mago\AvailableUntil(80099)]
const T_BAD_CHARACTER = 401;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_BAD_CHARACTER = 405;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80499)]
const T_BAD_CHARACTER = 409;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80099)]
const T_BAD_CHARACTER = 401;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80399)]
const T_BAD_CHARACTER = 405;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80499)]
const T_BAD_CHARACTER = 409;

#[Mago\AvailableSince(80500)]
const T_BAD_CHARACTER = 411;

const T_NAME_FULLY_QUALIFIED = 263;

const T_NAME_RELATIVE = 264;

const T_NAME_QUALIFIED = 265;

#[Mago\AvailableUntil(80099)]
const T_NULLSAFE_OBJECT_OPERATOR = 383;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_NULLSAFE_OBJECT_OPERATOR = 385;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80499)]
const T_NULLSAFE_OBJECT_OPERATOR = 389;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80099)]
const T_NULLSAFE_OBJECT_OPERATOR = 383;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80399)]
const T_NULLSAFE_OBJECT_OPERATOR = 385;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80499)]
const T_NULLSAFE_OBJECT_OPERATOR = 389;

#[Mago\AvailableSince(80500)]
const T_NULLSAFE_OBJECT_OPERATOR = 390;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_AMPERSAND_FOLLOWED_BY_VAR_OR_VARARG = 403;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80499)]
const T_AMPERSAND_FOLLOWED_BY_VAR_OR_VARARG = 407;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80399)]
const T_AMPERSAND_FOLLOWED_BY_VAR_OR_VARARG = 403;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80499)]
const T_AMPERSAND_FOLLOWED_BY_VAR_OR_VARARG = 407;

#[Mago\AvailableSince(80500)]
const T_AMPERSAND_FOLLOWED_BY_VAR_OR_VARARG = 409;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_AMPERSAND_NOT_FOLLOWED_BY_VAR_OR_VARARG = 404;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80499)]
const T_AMPERSAND_NOT_FOLLOWED_BY_VAR_OR_VARARG = 408;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80399)]
const T_AMPERSAND_NOT_FOLLOWED_BY_VAR_OR_VARARG = 404;

#[Mago\AvailableSince(80500)]
#[Mago\AvailableUntil(80499)]
const T_AMPERSAND_NOT_FOLLOWED_BY_VAR_OR_VARARG = 408;

#[Mago\AvailableSince(80500)]
const T_AMPERSAND_NOT_FOLLOWED_BY_VAR_OR_VARARG = 410;

#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80399)]
const T_READONLY = 327;

#[Mago\AvailableSince(80400)]
#[Mago\AvailableUntil(80399)]
const T_READONLY = 327;

#[Mago\AvailableSince(80400)]
const T_READONLY = 330;

#[Mago\AvailableSince(80400)]
const T_PRIVATE_SET = 327;

#[Mago\AvailableSince(80400)]
const T_PROTECTED_SET = 328;

#[Mago\AvailableSince(80400)]
const T_PUBLIC_SET = 329;

#[Mago\AvailableSince(80500)]
const T_VOID_CAST = 388;

#[Mago\AvailableSince(80500)]
const T_PIPE = 408;
