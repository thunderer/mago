<?php

#[Mago\NotCloneable]
class Collator
{
    #[Mago\AvailableUntil(80399)]
    public const DEFAULT_VALUE = -1;

    #[Mago\AvailableSince(80400)]
    public const int DEFAULT_VALUE = -1;

    #[Mago\AvailableUntil(80399)]
    public const PRIMARY = 0;

    #[Mago\AvailableSince(80400)]
    public const int PRIMARY = 0;

    #[Mago\AvailableUntil(80399)]
    public const SECONDARY = 1;

    #[Mago\AvailableSince(80400)]
    public const int SECONDARY = 1;

    #[Mago\AvailableUntil(80399)]
    public const TERTIARY = 2;

    #[Mago\AvailableSince(80400)]
    public const int TERTIARY = 2;

    #[Mago\AvailableUntil(80399)]
    public const DEFAULT_STRENGTH = 2;

    #[Mago\AvailableSince(80400)]
    public const int DEFAULT_STRENGTH = 2;

    #[Mago\AvailableUntil(80399)]
    public const QUATERNARY = 3;

    #[Mago\AvailableSince(80400)]
    public const int QUATERNARY = 3;

    #[Mago\AvailableUntil(80399)]
    public const IDENTICAL = 15;

    #[Mago\AvailableSince(80400)]
    public const int IDENTICAL = 15;

    #[Mago\AvailableUntil(80399)]
    public const OFF = 16;

    #[Mago\AvailableSince(80400)]
    public const int OFF = 16;

    #[Mago\AvailableUntil(80399)]
    public const ON = 17;

    #[Mago\AvailableSince(80400)]
    public const int ON = 17;

    #[Mago\AvailableUntil(80399)]
    public const SHIFTED = 20;

    #[Mago\AvailableSince(80400)]
    public const int SHIFTED = 20;

    #[Mago\AvailableUntil(80399)]
    public const NON_IGNORABLE = 21;

    #[Mago\AvailableSince(80400)]
    public const int NON_IGNORABLE = 21;

    #[Mago\AvailableUntil(80399)]
    public const LOWER_FIRST = 24;

    #[Mago\AvailableSince(80400)]
    public const int LOWER_FIRST = 24;

    #[Mago\AvailableUntil(80399)]
    public const UPPER_FIRST = 25;

    #[Mago\AvailableSince(80400)]
    public const int UPPER_FIRST = 25;

    #[Mago\AvailableUntil(80399)]
    public const FRENCH_COLLATION = 0;

    #[Mago\AvailableSince(80400)]
    public const int FRENCH_COLLATION = 0;

    #[Mago\AvailableUntil(80399)]
    public const ALTERNATE_HANDLING = 1;

    #[Mago\AvailableSince(80400)]
    public const int ALTERNATE_HANDLING = 1;

    #[Mago\AvailableUntil(80399)]
    public const CASE_FIRST = 2;

    #[Mago\AvailableSince(80400)]
    public const int CASE_FIRST = 2;

    #[Mago\AvailableUntil(80399)]
    public const CASE_LEVEL = 3;

    #[Mago\AvailableSince(80400)]
    public const int CASE_LEVEL = 3;

    #[Mago\AvailableUntil(80399)]
    public const NORMALIZATION_MODE = 4;

    #[Mago\AvailableSince(80400)]
    public const int NORMALIZATION_MODE = 4;

    #[Mago\AvailableUntil(80399)]
    public const STRENGTH = 5;

    #[Mago\AvailableSince(80400)]
    public const int STRENGTH = 5;

    #[Mago\AvailableUntil(80399)]
    public const HIRAGANA_QUATERNARY_MODE = 6;

    #[Mago\AvailableSince(80400)]
    public const int HIRAGANA_QUATERNARY_MODE = 6;

    #[Mago\AvailableUntil(80399)]
    public const NUMERIC_COLLATION = 7;

    #[Mago\AvailableSince(80400)]
    public const int NUMERIC_COLLATION = 7;

    #[Mago\AvailableUntil(80399)]
    public const SORT_REGULAR = 0;

    #[Mago\AvailableSince(80400)]
    public const int SORT_REGULAR = 0;

    #[Mago\AvailableUntil(80399)]
    public const SORT_STRING = 1;

    #[Mago\AvailableSince(80400)]
    public const int SORT_STRING = 1;

    #[Mago\AvailableUntil(80399)]
    public const SORT_NUMERIC = 2;

    #[Mago\AvailableSince(80400)]
    public const int SORT_NUMERIC = 2;

    /**
     * @pure
     */
    public function __construct(string $locale) {}

    /**
     * @pure
     * @tentative-return-type
     */
    public static function create(string $locale): ?Collator {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function compare(string $string1, string $string2): int|false {}

    /**
     * @param array<string> &$array
     * @tentative-return-type
     */
    public function sort(array &$array, int $flags = 0): bool {}

    /**
     * @param array<string> &$array
     * @tentative-return-type
     */
    public function sortWithSortKeys(array &$array): bool {}

    /**
     * @param array<string> &$array
     * @tentative-return-type
     */
    public function asort(array &$array, int $flags = 0): bool {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getAttribute(int $attribute): int|false {}

    /** @tentative-return-type */
    public function setAttribute(int $attribute, int $value): bool {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getStrength(): int {}

    /** @return bool */
    #[Mago\AvailableUntil(80399)]
    public function setStrength(int $strength) {}

    /**
     * @tentative-return-type
     * @return bool
     */
    #[Mago\AvailableSince(80400)]
    public function setStrength(int $strength): true {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getErrorCode(): int|false {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getLocale(int $type): string|false {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getErrorMessage(): string|false {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getSortKey(string $string): string|false {}
}

class NumberFormatter
{
    #[Mago\AvailableUntil(80399)]
    public const CURRENCY_ACCOUNTING = 12;

    #[Mago\AvailableSince(80400)]
    public const int CURRENCY_ACCOUNTING = 12;

    #[Mago\AvailableUntil(80399)]
    public const PATTERN_DECIMAL = 0;

    #[Mago\AvailableSince(80400)]
    public const int PATTERN_DECIMAL = 0;

    #[Mago\AvailableUntil(80399)]
    public const DECIMAL = 1;

    #[Mago\AvailableSince(80400)]
    public const int DECIMAL = 1;

    #[Mago\AvailableUntil(80399)]
    public const CURRENCY = 2;

    #[Mago\AvailableSince(80400)]
    public const int CURRENCY = 2;

    #[Mago\AvailableUntil(80399)]
    public const PERCENT = 3;

    #[Mago\AvailableSince(80400)]
    public const int PERCENT = 3;

    #[Mago\AvailableUntil(80399)]
    public const SCIENTIFIC = 4;

    #[Mago\AvailableSince(80400)]
    public const int SCIENTIFIC = 4;

    #[Mago\AvailableUntil(80399)]
    public const SPELLOUT = 5;

    #[Mago\AvailableSince(80400)]
    public const int SPELLOUT = 5;

    #[Mago\AvailableUntil(80399)]
    public const ORDINAL = 6;

    #[Mago\AvailableSince(80400)]
    public const int ORDINAL = 6;

    #[Mago\AvailableUntil(80399)]
    public const DURATION = 7;

    #[Mago\AvailableSince(80400)]
    public const int DURATION = 7;

    #[Mago\AvailableUntil(80399)]
    public const PATTERN_RULEBASED = 9;

    #[Mago\AvailableSince(80400)]
    public const int PATTERN_RULEBASED = 9;

    #[Mago\AvailableUntil(80399)]
    public const IGNORE = 0;

    #[Mago\AvailableSince(80400)]
    public const int IGNORE = 0;

    #[Mago\AvailableUntil(80399)]
    public const DEFAULT_STYLE = 1;

    #[Mago\AvailableSince(80400)]
    public const int DEFAULT_STYLE = 1;

    #[Mago\AvailableUntil(80399)]
    public const ROUND_CEILING = 0;

    #[Mago\AvailableSince(80400)]
    public const int ROUND_CEILING = 0;

    #[Mago\AvailableUntil(80399)]
    public const ROUND_FLOOR = 1;

    #[Mago\AvailableSince(80400)]
    public const int ROUND_FLOOR = 1;

    #[Mago\AvailableUntil(80399)]
    public const ROUND_DOWN = 2;

    #[Mago\AvailableSince(80400)]
    public const int ROUND_DOWN = 2;

    #[Mago\AvailableUntil(80399)]
    public const ROUND_UP = 3;

    #[Mago\AvailableSince(80400)]
    public const int ROUND_UP = 3;

    #[Mago\AvailableUntil(80399)]
    public const ROUND_HALFEVEN = 4;

    #[Mago\AvailableSince(80400)]
    public const int ROUND_HALFEVEN = 4;

    #[Mago\AvailableUntil(80399)]
    public const ROUND_HALFDOWN = 5;

    #[Mago\AvailableSince(80400)]
    public const int ROUND_HALFDOWN = 5;

    #[Mago\AvailableUntil(80399)]
    public const ROUND_HALFUP = 6;

    #[Mago\AvailableSince(80400)]
    public const int ROUND_HALFUP = 6;

    #[Mago\AvailableUntil(80399)]
    public const PAD_BEFORE_PREFIX = 0;

    #[Mago\AvailableSince(80400)]
    public const int PAD_BEFORE_PREFIX = 0;

    #[Mago\AvailableUntil(80399)]
    public const PAD_AFTER_PREFIX = 1;

    #[Mago\AvailableSince(80400)]
    public const int PAD_AFTER_PREFIX = 1;

    #[Mago\AvailableUntil(80399)]
    public const PAD_BEFORE_SUFFIX = 2;

    #[Mago\AvailableSince(80400)]
    public const int PAD_BEFORE_SUFFIX = 2;

    #[Mago\AvailableUntil(80399)]
    public const PAD_AFTER_SUFFIX = 3;

    #[Mago\AvailableSince(80400)]
    public const int PAD_AFTER_SUFFIX = 3;

    #[Mago\AvailableUntil(80399)]
    public const PARSE_INT_ONLY = 0;

    #[Mago\AvailableSince(80400)]
    public const int PARSE_INT_ONLY = 0;

    #[Mago\AvailableUntil(80399)]
    public const GROUPING_USED = 1;

    #[Mago\AvailableSince(80400)]
    public const int GROUPING_USED = 1;

    #[Mago\AvailableUntil(80399)]
    public const DECIMAL_ALWAYS_SHOWN = 2;

    #[Mago\AvailableSince(80400)]
    public const int DECIMAL_ALWAYS_SHOWN = 2;

    #[Mago\AvailableUntil(80399)]
    public const MAX_INTEGER_DIGITS = 3;

    #[Mago\AvailableSince(80400)]
    public const int MAX_INTEGER_DIGITS = 3;

    #[Mago\AvailableUntil(80399)]
    public const MIN_INTEGER_DIGITS = 4;

    #[Mago\AvailableSince(80400)]
    public const int MIN_INTEGER_DIGITS = 4;

    #[Mago\AvailableUntil(80399)]
    public const INTEGER_DIGITS = 5;

    #[Mago\AvailableSince(80400)]
    public const int INTEGER_DIGITS = 5;

    #[Mago\AvailableUntil(80399)]
    public const MAX_FRACTION_DIGITS = 6;

    #[Mago\AvailableSince(80400)]
    public const int MAX_FRACTION_DIGITS = 6;

    #[Mago\AvailableUntil(80399)]
    public const MIN_FRACTION_DIGITS = 7;

    #[Mago\AvailableSince(80400)]
    public const int MIN_FRACTION_DIGITS = 7;

    #[Mago\AvailableUntil(80399)]
    public const FRACTION_DIGITS = 8;

    #[Mago\AvailableSince(80400)]
    public const int FRACTION_DIGITS = 8;

    #[Mago\AvailableUntil(80399)]
    public const MULTIPLIER = 9;

    #[Mago\AvailableSince(80400)]
    public const int MULTIPLIER = 9;

    #[Mago\AvailableUntil(80399)]
    public const GROUPING_SIZE = 10;

    #[Mago\AvailableSince(80400)]
    public const int GROUPING_SIZE = 10;

    #[Mago\AvailableUntil(80399)]
    public const ROUNDING_MODE = 11;

    #[Mago\AvailableSince(80400)]
    public const int ROUNDING_MODE = 11;

    #[Mago\AvailableUntil(80399)]
    public const ROUNDING_INCREMENT = 12;

    #[Mago\AvailableSince(80400)]
    public const int ROUNDING_INCREMENT = 12;

    #[Mago\AvailableUntil(80399)]
    public const FORMAT_WIDTH = 13;

    #[Mago\AvailableSince(80400)]
    public const int FORMAT_WIDTH = 13;

    #[Mago\AvailableUntil(80399)]
    public const PADDING_POSITION = 14;

    #[Mago\AvailableSince(80400)]
    public const int PADDING_POSITION = 14;

    #[Mago\AvailableUntil(80399)]
    public const SECONDARY_GROUPING_SIZE = 15;

    #[Mago\AvailableSince(80400)]
    public const int SECONDARY_GROUPING_SIZE = 15;

    #[Mago\AvailableUntil(80399)]
    public const SIGNIFICANT_DIGITS_USED = 16;

    #[Mago\AvailableSince(80400)]
    public const int SIGNIFICANT_DIGITS_USED = 16;

    #[Mago\AvailableUntil(80399)]
    public const MIN_SIGNIFICANT_DIGITS = 17;

    #[Mago\AvailableSince(80400)]
    public const int MIN_SIGNIFICANT_DIGITS = 17;

    #[Mago\AvailableUntil(80399)]
    public const MAX_SIGNIFICANT_DIGITS = 18;

    #[Mago\AvailableSince(80400)]
    public const int MAX_SIGNIFICANT_DIGITS = 18;

    #[Mago\AvailableUntil(80399)]
    public const LENIENT_PARSE = 19;

    #[Mago\AvailableSince(80400)]
    public const int LENIENT_PARSE = 19;

    #[Mago\AvailableUntil(80399)]
    public const POSITIVE_PREFIX = 0;

    #[Mago\AvailableSince(80400)]
    public const int POSITIVE_PREFIX = 0;

    #[Mago\AvailableUntil(80399)]
    public const POSITIVE_SUFFIX = 1;

    #[Mago\AvailableSince(80400)]
    public const int POSITIVE_SUFFIX = 1;

    #[Mago\AvailableUntil(80399)]
    public const NEGATIVE_PREFIX = 2;

    #[Mago\AvailableSince(80400)]
    public const int NEGATIVE_PREFIX = 2;

    #[Mago\AvailableUntil(80399)]
    public const NEGATIVE_SUFFIX = 3;

    #[Mago\AvailableSince(80400)]
    public const int NEGATIVE_SUFFIX = 3;

    #[Mago\AvailableUntil(80399)]
    public const PADDING_CHARACTER = 4;

    #[Mago\AvailableSince(80400)]
    public const int PADDING_CHARACTER = 4;

    #[Mago\AvailableUntil(80399)]
    public const CURRENCY_CODE = 5;

    #[Mago\AvailableSince(80400)]
    public const int CURRENCY_CODE = 5;

    #[Mago\AvailableUntil(80399)]
    public const DEFAULT_RULESET = 6;

    #[Mago\AvailableSince(80400)]
    public const int DEFAULT_RULESET = 6;

    #[Mago\AvailableUntil(80399)]
    public const PUBLIC_RULESETS = 7;

    #[Mago\AvailableSince(80400)]
    public const int PUBLIC_RULESETS = 7;

    #[Mago\AvailableUntil(80399)]
    public const DECIMAL_SEPARATOR_SYMBOL = 0;

    #[Mago\AvailableSince(80400)]
    public const int DECIMAL_SEPARATOR_SYMBOL = 0;

    #[Mago\AvailableUntil(80399)]
    public const GROUPING_SEPARATOR_SYMBOL = 1;

    #[Mago\AvailableSince(80400)]
    public const int GROUPING_SEPARATOR_SYMBOL = 1;

    #[Mago\AvailableUntil(80399)]
    public const PATTERN_SEPARATOR_SYMBOL = 2;

    #[Mago\AvailableSince(80400)]
    public const int PATTERN_SEPARATOR_SYMBOL = 2;

    #[Mago\AvailableUntil(80399)]
    public const PERCENT_SYMBOL = 3;

    #[Mago\AvailableSince(80400)]
    public const int PERCENT_SYMBOL = 3;

    #[Mago\AvailableUntil(80399)]
    public const ZERO_DIGIT_SYMBOL = 4;

    #[Mago\AvailableSince(80400)]
    public const int ZERO_DIGIT_SYMBOL = 4;

    #[Mago\AvailableUntil(80399)]
    public const DIGIT_SYMBOL = 5;

    #[Mago\AvailableSince(80400)]
    public const int DIGIT_SYMBOL = 5;

    #[Mago\AvailableUntil(80399)]
    public const MINUS_SIGN_SYMBOL = 6;

    #[Mago\AvailableSince(80400)]
    public const int MINUS_SIGN_SYMBOL = 6;

    #[Mago\AvailableUntil(80399)]
    public const PLUS_SIGN_SYMBOL = 7;

    #[Mago\AvailableSince(80400)]
    public const int PLUS_SIGN_SYMBOL = 7;

    #[Mago\AvailableUntil(80399)]
    public const CURRENCY_SYMBOL = 8;

    #[Mago\AvailableSince(80400)]
    public const int CURRENCY_SYMBOL = 8;

    #[Mago\AvailableUntil(80399)]
    public const INTL_CURRENCY_SYMBOL = 9;

    #[Mago\AvailableSince(80400)]
    public const int INTL_CURRENCY_SYMBOL = 9;

    #[Mago\AvailableUntil(80399)]
    public const MONETARY_SEPARATOR_SYMBOL = 10;

    #[Mago\AvailableSince(80400)]
    public const int MONETARY_SEPARATOR_SYMBOL = 10;

    #[Mago\AvailableUntil(80399)]
    public const EXPONENTIAL_SYMBOL = 11;

    #[Mago\AvailableSince(80400)]
    public const int EXPONENTIAL_SYMBOL = 11;

    #[Mago\AvailableUntil(80399)]
    public const PERMILL_SYMBOL = 12;

    #[Mago\AvailableSince(80400)]
    public const int PERMILL_SYMBOL = 12;

    #[Mago\AvailableUntil(80399)]
    public const PAD_ESCAPE_SYMBOL = 13;

    #[Mago\AvailableSince(80400)]
    public const int PAD_ESCAPE_SYMBOL = 13;

    #[Mago\AvailableUntil(80399)]
    public const INFINITY_SYMBOL = 14;

    #[Mago\AvailableSince(80400)]
    public const int INFINITY_SYMBOL = 14;

    #[Mago\AvailableUntil(80399)]
    public const NAN_SYMBOL = 15;

    #[Mago\AvailableSince(80400)]
    public const int NAN_SYMBOL = 15;

    #[Mago\AvailableUntil(80399)]
    public const SIGNIFICANT_DIGIT_SYMBOL = 16;

    #[Mago\AvailableSince(80400)]
    public const int SIGNIFICANT_DIGIT_SYMBOL = 16;

    #[Mago\AvailableUntil(80399)]
    public const MONETARY_GROUPING_SEPARATOR_SYMBOL = 17;

    #[Mago\AvailableSince(80400)]
    public const int MONETARY_GROUPING_SEPARATOR_SYMBOL = 17;

    #[Mago\AvailableUntil(80399)]
    public const TYPE_DEFAULT = 0;

    #[Mago\AvailableSince(80400)]
    public const int TYPE_DEFAULT = 0;

    #[Mago\AvailableUntil(80399)]
    public const TYPE_INT32 = 1;

    #[Mago\AvailableSince(80400)]
    public const int TYPE_INT32 = 1;

    #[Mago\AvailableUntil(80399)]
    public const TYPE_INT64 = 2;

    #[Mago\AvailableSince(80400)]
    public const int TYPE_INT64 = 2;

    #[Mago\AvailableUntil(80399)]
    public const TYPE_DOUBLE = 3;

    #[Mago\AvailableSince(80400)]
    public const int TYPE_DOUBLE = 3;

    #[Mago\AvailableUntil(80399)]
    public const TYPE_CURRENCY = 4;

    #[Deprecated(since: '8.4')]
    #[Mago\AvailableSince(80400)]
    public const int TYPE_CURRENCY = 4;

    #[Mago\AvailableSince(80400)]
    public const int ROUND_TOWARD_ZERO = 2;

    #[Mago\AvailableSince(80400)]
    public const int ROUND_AWAY_FROM_ZERO = 3;

    #[Mago\AvailableSince(80400)]
    public const int ROUND_HALFODD = 8;

    #[Mago\AvailableSince(80500)]
    public const int DECIMAL_COMPACT_SHORT = 14;

    #[Mago\AvailableSince(80500)]
    public const int DECIMAL_COMPACT_LONG = 15;

    #[Mago\AvailableSince(80500)]
    public const int CURRENCY_ISO = 10;

    #[Mago\AvailableSince(80500)]
    public const int CURRENCY_PLURAL = 11;

    #[Mago\AvailableSince(80500)]
    public const int CASH_CURRENCY = 13;

    #[Mago\AvailableSince(80500)]
    public const int CURRENCY_STANDARD = 16;

    /**
     * @pure
     */
    public function __construct(string $locale, int $style, ?string $pattern = null) {}

    /** @tentative-return-type */
    public static function create(string $locale, int $style, ?string $pattern = null): ?NumberFormatter {}

    /** @tentative-return-type */
    public function format(int|float $num, int $type = 0): string|false {}

    /**
     * @param-out int $offset
     * @tentative-return-type
     */
    public function parse(string $string, int $type = NumberFormatter::TYPE_DOUBLE, &$offset = null): int|float|false {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function formatCurrency(float $amount, string $currency): string|false {}

    /**
     * @param-out string $currency
     * @param-out int $offset
     * @tentative-return-type
     */
    public function parseCurrency(string $string, &$currency, &$offset = null): float|false {}

    /** @tentative-return-type */
    public function setAttribute(int $attribute, int|float $value): bool {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getAttribute(int $attribute): int|float|false {}

    /** @tentative-return-type */
    public function setTextAttribute(int $attribute, string $value): bool {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getTextAttribute(int $attribute): string|false {}

    /** @tentative-return-type */
    public function setSymbol(int $symbol, string $value): bool {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getSymbol(int $symbol): string|false {}

    /** @tentative-return-type */
    public function setPattern(string $pattern): bool {}

    /**
     * @return string|false
     *
     * @pure
     * @tentative-return-type
     */
    public function getPattern(): string|false {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getLocale(int $type = 0): string|false {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getErrorCode(): int {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getErrorMessage(): string {}
}

class Normalizer
{
    #[Mago\AvailableUntil(80399)]
    public const NFKC_CF = 48;

    #[Mago\AvailableSince(80400)]
    public const int NFKC_CF = 48;

    #[Mago\AvailableUntil(80399)]
    public const FORM_KC_CF = 48;

    #[Mago\AvailableSince(80400)]
    public const int FORM_KC_CF = 48;

    #[Mago\AvailableUntil(80399)]
    public const FORM_D = 4;

    #[Mago\AvailableSince(80400)]
    public const int FORM_D = 4;

    #[Mago\AvailableUntil(80399)]
    public const NFD = 4;

    #[Mago\AvailableSince(80400)]
    public const int NFD = 4;

    #[Mago\AvailableUntil(80399)]
    public const FORM_KD = 8;

    #[Mago\AvailableSince(80400)]
    public const int FORM_KD = 8;

    #[Mago\AvailableUntil(80399)]
    public const NFKD = 8;

    #[Mago\AvailableSince(80400)]
    public const int NFKD = 8;

    #[Mago\AvailableUntil(80399)]
    public const FORM_C = 16;

    #[Mago\AvailableSince(80400)]
    public const int FORM_C = 16;

    #[Mago\AvailableUntil(80399)]
    public const NFC = 16;

    #[Mago\AvailableSince(80400)]
    public const int NFC = 16;

    #[Mago\AvailableUntil(80399)]
    public const FORM_KC = 32;

    #[Mago\AvailableSince(80400)]
    public const int FORM_KC = 32;

    #[Mago\AvailableUntil(80399)]
    public const NFKC = 32;

    #[Mago\AvailableSince(80400)]
    public const int NFKC = 32;

    /** @tentative-return-type */
    public static function normalize(string $string, int $form = Normalizer::FORM_C): string|false {}

    /** @tentative-return-type */
    public static function isNormalized(string $string, int $form = Normalizer::FORM_C): bool {}

    /** @tentative-return-type */
    public static function getRawDecomposition(string $string, int $form = 16): ?string {}
}

class Locale
{
    #[Mago\AvailableUntil(80399)]
    public const ACTUAL_LOCALE = 0;

    #[Mago\AvailableSince(80400)]
    public const int ACTUAL_LOCALE = 0;

    #[Mago\AvailableUntil(80399)]
    public const VALID_LOCALE = 1;

    #[Mago\AvailableSince(80400)]
    public const int VALID_LOCALE = 1;

    #[Mago\AvailableUntil(80399)]
    public const DEFAULT_LOCALE = null;

    #[Mago\AvailableSince(80400)]
    public const null DEFAULT_LOCALE = null;

    #[Mago\AvailableUntil(80399)]
    public const LANG_TAG = 'language';

    #[Mago\AvailableSince(80400)]
    public const string LANG_TAG = 'language';

    #[Mago\AvailableUntil(80399)]
    public const EXTLANG_TAG = 'extlang';

    #[Mago\AvailableSince(80400)]
    public const string EXTLANG_TAG = 'extlang';

    #[Mago\AvailableUntil(80399)]
    public const SCRIPT_TAG = 'script';

    #[Mago\AvailableSince(80400)]
    public const string SCRIPT_TAG = 'script';

    #[Mago\AvailableUntil(80399)]
    public const REGION_TAG = 'region';

    #[Mago\AvailableSince(80400)]
    public const string REGION_TAG = 'region';

    #[Mago\AvailableUntil(80399)]
    public const VARIANT_TAG = 'variant';

    #[Mago\AvailableSince(80400)]
    public const string VARIANT_TAG = 'variant';

    #[Mago\AvailableUntil(80399)]
    public const GRANDFATHERED_LANG_TAG = 'grandfathered';

    #[Mago\AvailableSince(80400)]
    public const string GRANDFATHERED_LANG_TAG = 'grandfathered';

    #[Mago\AvailableUntil(80399)]
    public const PRIVATE_TAG = 'private';

    #[Mago\AvailableSince(80400)]
    public const string PRIVATE_TAG = 'private';

    /** @tentative-return-type */
    public static function getDefault(): string {}

    /** @return bool */
    #[Mago\AvailableUntil(80399)]
    public static function setDefault(string $locale) {}

    /**
     * @tentative-return-type
     * @return bool
     */
    #[Mago\AvailableSince(80400)]
    public static function setDefault(string $locale): true {}

    /** @tentative-return-type */
    public static function getPrimaryLanguage(string $locale): ?string {}

    /** @tentative-return-type */
    public static function getScript(string $locale): ?string {}

    /** @tentative-return-type */
    public static function getRegion(string $locale): ?string {}

    /** @tentative-return-type */
    public static function getKeywords(string $locale): array|false|null {}

    /** @tentative-return-type */
    public static function getDisplayScript(string $locale, ?string $displayLocale = null): string|false {}

    /** @tentative-return-type */
    public static function getDisplayRegion(string $locale, ?string $displayLocale = null): string|false {}

    /** @tentative-return-type */
    public static function getDisplayName(string $locale, ?string $displayLocale = null): string|false {}

    /** @tentative-return-type */
    public static function getDisplayLanguage(string $locale, ?string $displayLocale = null): string|false {}

    /** @tentative-return-type */
    public static function getDisplayVariant(string $locale, ?string $displayLocale = null): string|false {}

    #[Mago\AvailableSince(80600)]
    public static function getDisplayKeyword(string $keyword, ?string $displayLocale = null): string|false {}

    #[Mago\AvailableSince(80600)]
    public static function getDisplayKeywordValue(
        string $locale,
        string $keyword,
        ?string $displayLocale = null,
    ): string|false {}

    /** @tentative-return-type */
    public static function composeLocale(array $subtags): string|false {}

    /** @tentative-return-type */
    public static function parseLocale(string $locale): ?array {}

    /** @tentative-return-type */
    public static function getAllVariants(string $locale): ?array {}

    /** @tentative-return-type */
    public static function filterMatches(string $languageTag, string $locale, bool $canonicalize = false): ?bool {}

    /** @tentative-return-type */
    public static function lookup(
        array $languageTag,
        string $locale,
        bool $canonicalize = false,
        ?string $defaultLocale = null,
    ): ?string {}

    /** @tentative-return-type */
    public static function canonicalize(string $locale): ?string {}

    /** @tentative-return-type */
    public static function acceptFromHttp(string $header): string|false {}

    #[Mago\AvailableSince(80500)]
    public static function isRightToLeft(string $locale): bool {}

    #[Mago\AvailableSince(80500)]
    public static function addLikelySubtags(string $locale): string|false {}

    #[Mago\AvailableSince(80500)]
    public static function minimizeSubtags(string $locale): string|false {}
}

class MessageFormatter
{
    /**
     * @throws IntlException
     *
     * @pure
     */
    public function __construct(string $locale, string $pattern) {}

    /** @tentative-return-type */
    public static function create(string $locale, string $pattern): ?MessageFormatter {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function format(array $values): string|false {}

    /** @tentative-return-type */
    public static function formatMessage(string $locale, string $pattern, array $values): string|false {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function parse(string $string): array|false {}

    /** @tentative-return-type */
    public static function parseMessage(string $locale, string $pattern, string $message): array|false {}

    /** @tentative-return-type */
    public function setPattern(string $pattern): bool {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getPattern(): string|false {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getLocale(): string {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getErrorCode(): int {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getErrorMessage(): string {}
}

class IntlDateFormatter
{
    #[Mago\AvailableUntil(80399)]
    public const FULL = 0;

    #[Mago\AvailableSince(80400)]
    public const int FULL = 0;

    #[Mago\AvailableUntil(80399)]
    public const LONG = 1;

    #[Mago\AvailableSince(80400)]
    public const int LONG = 1;

    #[Mago\AvailableUntil(80399)]
    public const MEDIUM = 2;

    #[Mago\AvailableSince(80400)]
    public const int MEDIUM = 2;

    #[Mago\AvailableUntil(80399)]
    public const SHORT = 3;

    #[Mago\AvailableSince(80400)]
    public const int SHORT = 3;

    #[Mago\AvailableUntil(80399)]
    public const NONE = -1;

    #[Mago\AvailableSince(80400)]
    public const int NONE = -1;

    #[Mago\AvailableUntil(80399)]
    public const GREGORIAN = 1;

    #[Mago\AvailableSince(80400)]
    public const int GREGORIAN = 1;

    #[Mago\AvailableUntil(80399)]
    public const TRADITIONAL = 0;

    #[Mago\AvailableSince(80400)]
    public const int TRADITIONAL = 0;

    #[Mago\AvailableSince(80600)]
    public const int PROLEPTIC_GREGORIAN = -16;

    #[Mago\AvailableUntil(80399)]
    public const RELATIVE_FULL = 128;

    #[Mago\AvailableSince(80400)]
    public const int RELATIVE_FULL = 128;

    #[Mago\AvailableUntil(80399)]
    public const RELATIVE_LONG = 129;

    #[Mago\AvailableSince(80400)]
    public const int RELATIVE_LONG = 129;

    #[Mago\AvailableUntil(80399)]
    public const RELATIVE_MEDIUM = 130;

    #[Mago\AvailableSince(80400)]
    public const int RELATIVE_MEDIUM = 130;

    #[Mago\AvailableUntil(80399)]
    public const RELATIVE_SHORT = 131;

    #[Mago\AvailableSince(80400)]
    public const int RELATIVE_SHORT = 131;

    #[Mago\AvailableSince(80400)]
    public const int PATTERN = -2;

    /**
     * @pure
     */
    #[Mago\AvailableUntil(80099)]
    public function __construct(
        ?string $locale,
        int $dateType,
        int $timeType,
        DateTimeZone|IntlTimeZone|null|string $timezone = null,
        $calendar = null,
        ?string $pattern = null,
    ) {}

    /**
     * @pure
     */
    #[Mago\AvailableSince(80100)]
    public function __construct(
        ?string $locale,
        int $dateType = 0,
        int $timeType = 0,
        DateTimeZone|IntlTimeZone|null|string $timezone = null,
        $calendar = null,
        ?string $pattern = null,
    ) {}

    /** @tentative-return-type */
    #[Mago\AvailableUntil(80099)]
    public static function create(
        ?string $locale,
        int $dateType,
        int $timeType,
        DateTimeZone|IntlTimeZone|null|string $timezone = null,
        IntlCalendar|int|null $calendar = null,
        ?string $pattern = null,
    ): ?IntlDateFormatter {}

    /** @tentative-return-type */
    #[Mago\AvailableSince(80100)]
    public static function create(
        ?string $locale,
        int $dateType = 0,
        int $timeType = 0,
        DateTimeZone|IntlTimeZone|null|string $timezone = null,
        IntlCalendar|int|null $calendar = null,
        ?string $pattern = null,
    ): ?IntlDateFormatter {}

    /**
     * @ignore-falsable-return
     *
     * @pure
     * @tentative-return-type
     */
    public function getDateType(): int|false {}

    /**
     * @ignore-falsable-return
     *
     * @pure
     * @tentative-return-type
     */
    public function getTimeType(): int|false {}

    /**
     * @ignore-falsable-return
     *
     * @pure
     * @tentative-return-type
     */
    public function getCalendar(): int|false {}

    /** @tentative-return-type */
    public function setCalendar(IntlCalendar|int|null $calendar): bool {}

    /**
     * @ignore-falsable-return
     *
     * @pure
     * @tentative-return-type
     */
    public function getTimeZoneId(): string|false {}

    /**
     * @ignore-falsable-return
     *
     * @pure
     * @tentative-return-type
     */
    public function getCalendarObject(): IntlCalendar|false|null {}

    /**
     * @ignore-falsable-return
     *
     * @pure
     * @tentative-return-type
     */
    public function getTimeZone(): IntlTimeZone|false {}

    /**
     * @return bool|null
     * @tentative-return-type
     */
    #[Mago\AvailableUntil(80299)]
    public function setTimeZone(DateTimeZone|IntlTimeZone|null|string $timezone): bool|null {}

    /**
     * @return bool|null
     * @tentative-return-type
     */
    #[Mago\AvailableSince(80300)]
    public function setTimeZone(DateTimeZone|IntlTimeZone|null|string $timezone): bool {}

    /** @tentative-return-type */
    public function setPattern(string $pattern): bool {}

    /**
     * @ignore-falsable-return
     *
     * @pure
     * @tentative-return-type
     */
    public function getPattern(): string|false {}

    /**
     * @ignore-falsable-return
     *
     * @pure
     * @tentative-return-type
     */
    public function getLocale(int $type = 0): string|false {}

    /** @tentative-return-type */
    public function setLenient(bool $lenient): void {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function isLenient(): bool {}

    /**
     * @param DateTimeInterface|IntlCalendar|array{
     *   0?: int,
     *   1?: int,
     *   2?: int,
     *   3?: int,
     *   4?: int,
     *   5?: int,
     *   6?: int,
     *   7?: int,
     *   8?: int,
     *   tm_hour?: int,
     *   tm_isdst?: int,
     *   tm_mday?: int,
     *   tm_min?: int,
     *   tm_mon?: int,
     *   tm_sec?: int,
     *   tm_wday?: int,
     *   tm_yday?: int,
     *   tm_year?: int,
     * }|float|int|string $datetime
     *
     * @ignore-falsable-return
     * @tentative-return-type
     */
    public function format(IntlCalendar|DateTimeInterface|array|string|int|float $datetime): string|false {}

    /**
     * @param IntlCalendar|DateTimeInterface $datetime
     * @param null|int|string|array<string|int> $format
     *
     * @ignore-falsable-return
     * @tentative-return-type
     */
    public static function formatObject($datetime, $format = null, ?string $locale = null): string|false {}

    /**
     * @param-out int $offset
     *
     * @ignore-falsable-return
     * @tentative-return-type
     */
    public function parse(string $string, &$offset = null): int|float|false {}

    /**
     * @param-out int $offset
     *
     * @ignore-falsable-return
     * @tentative-return-type
     */
    public function localtime(string $string, &$offset = null): array|false {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getErrorCode(): int {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getErrorMessage(): string {}

    /**
     * @ignore-falsable-return
     */
    #[Mago\AvailableSince(80400)]
    public function parseToCalendar(string $string, &$offset = null): int|float|false {}
}

#[Mago\NotCloneable]
class ResourceBundle implements IteratorAggregate, ArrayAccess, Countable
{
    /**
     * @pure
     */
    public function __construct(?string $locale, ?string $bundle, bool $fallback = true) {}

    /** @tentative-return-type */
    public static function create(?string $locale, ?string $bundle, bool $fallback = true): ?ResourceBundle {}

    /**
     * @return ResourceBundle|array|string|int|null
     *
     * @pure
     * @tentative-return-type
     */
    #[Mago\AvailableUntil(80399)]
    public function get(string|int $index, bool $fallback = true): mixed {}

    /**
     * @return ResourceBundle|array|string|int|null
     *
     * @pure
     * @tentative-return-type
     */
    #[Mago\AvailableSince(80400)]
    public function get(string|int $index, bool $fallback = true): array|int|null|ResourceBundle|string {}

    /**
     * @return int<0, max>
     *
     * @pure
     * @tentative-return-type
     */
    public function count(): int {}

    /** @tentative-return-type */
    public static function getLocales(string $bundle): array|false {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getErrorCode(): int {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getErrorMessage(): string {}

    /**
     * @pure
     */
    public function getIterator(): Iterator {}

    /**
     * @param string|int $offset
     *
     * @pure
     */
    public function offsetExists($offset): bool {}

    /**
     * @param string|int $offset
     *
     * @return ResourceBundle|array|string|int|null
     *
     * @pure
     */
    public function offsetGet($offset) {}

    /**
     * @param string|int $offset
     */
    public function offsetSet($offset, mixed $value): void {}

    /**
     * @param string|int $offset
     */
    public function offsetUnset($offset): void {}
}

class Transliterator
{
    #[Mago\AvailableUntil(80399)]
    public const FORWARD = 0;

    #[Mago\AvailableSince(80400)]
    public const int FORWARD = 0;

    #[Mago\AvailableUntil(80399)]
    public const REVERSE = 1;

    #[Mago\AvailableSince(80400)]
    public const int REVERSE = 1;

    public readonly string $id;

    final private function __construct() {}

    /** @tentative-return-type */
    public static function create(string $id, int $direction = 0): ?Transliterator {}

    /** @tentative-return-type */
    public static function createFromRules(string $rules, int $direction = 0): ?Transliterator {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function createInverse(): ?Transliterator {}

    /** @tentative-return-type */
    public static function listIDs(): array|false {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function transliterate(string $string, int $start = 0, int $end = -1): string|false {}

    /**
     * @pure
     * @tentative-return-type
     */
    #[Mago\AvailableUntil(80499)]
    public function getErrorCode(): int|false {}

    /**
     * @pure
     * @tentative-return-type
     * @return int|false
     */
    #[Mago\AvailableSince(80500)]
    public function getErrorCode(): int {}

    /**
     * @pure
     * @tentative-return-type
     */
    #[Mago\AvailableUntil(80499)]
    public function getErrorMessage(): string|false {}

    /**
     * @pure
     * @tentative-return-type
     * @return string|false
     */
    #[Mago\AvailableSince(80500)]
    public function getErrorMessage(): string {}
}

class Spoofchecker
{
    #[Mago\AvailableUntil(80399)]
    public const SINGLE_SCRIPT_CONFUSABLE = 1;

    #[Mago\AvailableSince(80400)]
    public const int SINGLE_SCRIPT_CONFUSABLE = 1;

    #[Mago\AvailableUntil(80399)]
    public const MIXED_SCRIPT_CONFUSABLE = 2;

    #[Mago\AvailableSince(80400)]
    public const int MIXED_SCRIPT_CONFUSABLE = 2;

    #[Mago\AvailableUntil(80399)]
    public const WHOLE_SCRIPT_CONFUSABLE = 4;

    #[Mago\AvailableSince(80400)]
    public const int WHOLE_SCRIPT_CONFUSABLE = 4;

    #[Mago\AvailableUntil(80399)]
    public const ANY_CASE = 8;

    #[Mago\AvailableSince(80400)]
    public const int ANY_CASE = 8;

    #[Mago\AvailableUntil(80399)]
    public const SINGLE_SCRIPT = 16;

    #[Mago\AvailableSince(80400)]
    public const int SINGLE_SCRIPT = 16;

    #[Mago\AvailableUntil(80399)]
    public const INVISIBLE = 32;

    #[Mago\AvailableSince(80400)]
    public const int INVISIBLE = 32;

    #[Mago\AvailableUntil(80399)]
    public const CHAR_LIMIT = 64;

    #[Mago\AvailableSince(80400)]
    public const int CHAR_LIMIT = 64;

    #[Mago\AvailableUntil(80399)]
    public const ASCII = 268435456;

    #[Mago\AvailableSince(80400)]
    public const int ASCII = 268435456;

    #[Mago\AvailableUntil(80399)]
    public const HIGHLY_RESTRICTIVE = 805306368;

    #[Mago\AvailableSince(80400)]
    public const int HIGHLY_RESTRICTIVE = 805306368;

    #[Mago\AvailableUntil(80399)]
    public const MODERATELY_RESTRICTIVE = 1073741824;

    #[Mago\AvailableSince(80400)]
    public const int MODERATELY_RESTRICTIVE = 1073741824;

    #[Mago\AvailableUntil(80399)]
    public const MINIMALLY_RESTRICTIVE = 1342177280;

    #[Mago\AvailableSince(80400)]
    public const int MINIMALLY_RESTRICTIVE = 1342177280;

    #[Mago\AvailableUntil(80399)]
    public const UNRESTRICTIVE = 1610612736;

    #[Mago\AvailableSince(80400)]
    public const int UNRESTRICTIVE = 1610612736;

    #[Mago\AvailableUntil(80399)]
    public const SINGLE_SCRIPT_RESTRICTIVE = 536870912;

    #[Mago\AvailableSince(80400)]
    public const int SINGLE_SCRIPT_RESTRICTIVE = 536870912;

    #[Mago\AvailableSince(80300)]
    #[Mago\AvailableUntil(80399)]
    public const MIXED_NUMBERS = 128;

    #[Mago\AvailableSince(80400)]
    public const int MIXED_NUMBERS = 128;

    #[Mago\AvailableSince(80300)]
    #[Mago\AvailableUntil(80399)]
    public const HIDDEN_OVERLAY = 256;

    #[Mago\AvailableSince(80400)]
    public const int HIDDEN_OVERLAY = 256;

    #[Mago\AvailableSince(80400)]
    public const int IGNORE_SPACE = 1;

    #[Mago\AvailableSince(80400)]
    public const int CASE_INSENSITIVE = 2;

    #[Mago\AvailableSince(80400)]
    public const int ADD_CASE_MAPPINGS = 4;

    #[Mago\AvailableSince(80400)]
    public const int SIMPLE_CASE_INSENSITIVE = 6;

    #[Mago\AvailableSince(80600)]
    public const int LTR = 0;

    #[Mago\AvailableSince(80600)]
    public const int RTL = 1;

    /**
     * @pure
     */
    public function __construct() {}

    /**
     * @param-out int $errorCode
     * @tentative-return-type
     */
    public function isSuspicious(string $string, &$errorCode = null): bool {}

    /**
     * @param-out int $errorCode
     * @tentative-return-type
     */
    public function areConfusable(string $string1, string $string2, &$errorCode = null): bool {}

    /** @tentative-return-type */
    public function setAllowedLocales(string $locales): void {}

    /** @tentative-return-type */
    public function setChecks(int $checks): void {}

    /** @tentative-return-type */
    public function setRestrictionLevel(int $level): void {}

    #[Mago\AvailableSince(80400)]
    public function setAllowedChars(string $pattern, int $patternOptions = 0): void {}

    #[Mago\AvailableSince(80600)]
    public function getSkeleton(string $string): string|false {}

    #[Mago\AvailableSince(80600)]
    public function getBidiSkeleton(int $direction, string $string): string|false {}

    /**
     * @param-out int $errorCode
     */
    #[Mago\AvailableSince(80600)]
    public function areBidiConfusable(int $direction, string $string1, string $string2, &$errorCode = null): bool {}
}

class IntlGregorianCalendar extends IntlCalendar
{
    /**
     * @param IntlTimeZone|DateTimeZone|string|int|null $timezoneOrYear
     * @param string|int|null $localeOrMonth
     * @param int $day
     * @param int $hour
     * @param int $minute
     * @param int $second
     */
    public function __construct(
        $timezoneOrYear = UNKNOWN,
        $localeOrMonth = UNKNOWN,
        $day = UNKNOWN,
        $hour = UNKNOWN,
        $minute = UNKNOWN,
        $second = UNKNOWN,
    ) {}

    /**
     * @return IntlGregorianCalendar
     * @tentative-return-type
     */
    public static function createInstance(DateTimeZone|IntlTimeZone|null|string $timezone = null, ?string $locale = null): IntlCalendar|null {}

    /**
     * @param float $timestamp
     * @tentative-return-type
     */
    public function setGregorianChange(float $timestamp): bool {}

    /**
     * @return float
     *
     * @pure
     * @tentative-return-type
     */
    public function getGregorianChange(): float {}

    /**
     * @param int $year
     * @return bool
     *
     * @pure
     * @tentative-return-type
     */
    public function isLeapYear(int $year): bool {}

    #[Mago\AvailableSince(80300)]
    public static function createFromDate(int $year, int $month, int $dayOfMonth): static {}

    #[Mago\AvailableSince(80300)]
    public static function createFromDateTime(
        int $year,
        int $month,
        int $dayOfMonth,
        int $hour,
        int $minute,
        ?int $second = null,
    ): static {}
}

class IntlCalendar
{
    #[Mago\AvailableUntil(80399)]
    public const FIELD_ERA = 0;

    #[Mago\AvailableSince(80400)]
    public const int FIELD_ERA = 0;

    #[Mago\AvailableUntil(80399)]
    public const FIELD_YEAR = 1;

    #[Mago\AvailableSince(80400)]
    public const int FIELD_YEAR = 1;

    #[Mago\AvailableUntil(80399)]
    public const FIELD_MONTH = 2;

    #[Mago\AvailableSince(80400)]
    public const int FIELD_MONTH = 2;

    #[Mago\AvailableUntil(80399)]
    public const FIELD_WEEK_OF_YEAR = 3;

    #[Mago\AvailableSince(80400)]
    public const int FIELD_WEEK_OF_YEAR = 3;

    #[Mago\AvailableUntil(80399)]
    public const FIELD_WEEK_OF_MONTH = 4;

    #[Mago\AvailableSince(80400)]
    public const int FIELD_WEEK_OF_MONTH = 4;

    #[Mago\AvailableUntil(80399)]
    public const FIELD_DATE = 5;

    #[Mago\AvailableSince(80400)]
    public const int FIELD_DATE = 5;

    #[Mago\AvailableUntil(80399)]
    public const FIELD_DAY_OF_YEAR = 6;

    #[Mago\AvailableSince(80400)]
    public const int FIELD_DAY_OF_YEAR = 6;

    #[Mago\AvailableUntil(80399)]
    public const FIELD_DAY_OF_WEEK = 7;

    #[Mago\AvailableSince(80400)]
    public const int FIELD_DAY_OF_WEEK = 7;

    #[Mago\AvailableUntil(80399)]
    public const FIELD_DAY_OF_WEEK_IN_MONTH = 8;

    #[Mago\AvailableSince(80400)]
    public const int FIELD_DAY_OF_WEEK_IN_MONTH = 8;

    #[Mago\AvailableUntil(80399)]
    public const FIELD_AM_PM = 9;

    #[Mago\AvailableSince(80400)]
    public const int FIELD_AM_PM = 9;

    #[Mago\AvailableUntil(80399)]
    public const FIELD_HOUR = 10;

    #[Mago\AvailableSince(80400)]
    public const int FIELD_HOUR = 10;

    #[Mago\AvailableUntil(80399)]
    public const FIELD_HOUR_OF_DAY = 11;

    #[Mago\AvailableSince(80400)]
    public const int FIELD_HOUR_OF_DAY = 11;

    #[Mago\AvailableUntil(80399)]
    public const FIELD_MINUTE = 12;

    #[Mago\AvailableSince(80400)]
    public const int FIELD_MINUTE = 12;

    #[Mago\AvailableUntil(80399)]
    public const FIELD_SECOND = 13;

    #[Mago\AvailableSince(80400)]
    public const int FIELD_SECOND = 13;

    #[Mago\AvailableUntil(80399)]
    public const FIELD_MILLISECOND = 14;

    #[Mago\AvailableSince(80400)]
    public const int FIELD_MILLISECOND = 14;

    #[Mago\AvailableUntil(80399)]
    public const FIELD_ZONE_OFFSET = 15;

    #[Mago\AvailableSince(80400)]
    public const int FIELD_ZONE_OFFSET = 15;

    #[Mago\AvailableUntil(80399)]
    public const FIELD_DST_OFFSET = 16;

    #[Mago\AvailableSince(80400)]
    public const int FIELD_DST_OFFSET = 16;

    #[Mago\AvailableUntil(80399)]
    public const FIELD_YEAR_WOY = 17;

    #[Mago\AvailableSince(80400)]
    public const int FIELD_YEAR_WOY = 17;

    #[Mago\AvailableUntil(80399)]
    public const FIELD_DOW_LOCAL = 18;

    #[Mago\AvailableSince(80400)]
    public const int FIELD_DOW_LOCAL = 18;

    #[Mago\AvailableUntil(80399)]
    public const FIELD_EXTENDED_YEAR = 19;

    #[Mago\AvailableSince(80400)]
    public const int FIELD_EXTENDED_YEAR = 19;

    #[Mago\AvailableUntil(80399)]
    public const FIELD_JULIAN_DAY = 20;

    #[Mago\AvailableSince(80400)]
    public const int FIELD_JULIAN_DAY = 20;

    #[Mago\AvailableUntil(80399)]
    public const FIELD_MILLISECONDS_IN_DAY = 21;

    #[Mago\AvailableSince(80400)]
    public const int FIELD_MILLISECONDS_IN_DAY = 21;

    #[Mago\AvailableUntil(80399)]
    public const FIELD_IS_LEAP_MONTH = 22;

    #[Mago\AvailableSince(80400)]
    public const int FIELD_IS_LEAP_MONTH = 22;

    #[Mago\AvailableUntil(80399)]
    public const FIELD_FIELD_COUNT = 23;

    #[Mago\AvailableSince(80400)]
    public const int FIELD_FIELD_COUNT = 23;

    #[Mago\AvailableUntil(80399)]
    public const FIELD_DAY_OF_MONTH = 5;

    #[Mago\AvailableSince(80400)]
    public const int FIELD_DAY_OF_MONTH = 5;

    #[Mago\AvailableUntil(80399)]
    public const DOW_SUNDAY = 1;

    #[Mago\AvailableSince(80400)]
    public const int DOW_SUNDAY = 1;

    #[Mago\AvailableUntil(80399)]
    public const DOW_MONDAY = 2;

    #[Mago\AvailableSince(80400)]
    public const int DOW_MONDAY = 2;

    #[Mago\AvailableUntil(80399)]
    public const DOW_TUESDAY = 3;

    #[Mago\AvailableSince(80400)]
    public const int DOW_TUESDAY = 3;

    #[Mago\AvailableUntil(80399)]
    public const DOW_WEDNESDAY = 4;

    #[Mago\AvailableSince(80400)]
    public const int DOW_WEDNESDAY = 4;

    #[Mago\AvailableUntil(80399)]
    public const DOW_THURSDAY = 5;

    #[Mago\AvailableSince(80400)]
    public const int DOW_THURSDAY = 5;

    #[Mago\AvailableUntil(80399)]
    public const DOW_FRIDAY = 6;

    #[Mago\AvailableSince(80400)]
    public const int DOW_FRIDAY = 6;

    #[Mago\AvailableUntil(80399)]
    public const DOW_SATURDAY = 7;

    #[Mago\AvailableSince(80400)]
    public const int DOW_SATURDAY = 7;

    #[Mago\AvailableUntil(80399)]
    public const DOW_TYPE_WEEKDAY = 0;

    #[Mago\AvailableSince(80400)]
    public const int DOW_TYPE_WEEKDAY = 0;

    #[Mago\AvailableUntil(80399)]
    public const DOW_TYPE_WEEKEND = 1;

    #[Mago\AvailableSince(80400)]
    public const int DOW_TYPE_WEEKEND = 1;

    #[Mago\AvailableUntil(80399)]
    public const DOW_TYPE_WEEKEND_OFFSET = 2;

    #[Mago\AvailableSince(80400)]
    public const int DOW_TYPE_WEEKEND_OFFSET = 2;

    #[Mago\AvailableUntil(80399)]
    public const DOW_TYPE_WEEKEND_CEASE = 3;

    #[Mago\AvailableSince(80400)]
    public const int DOW_TYPE_WEEKEND_CEASE = 3;

    #[Mago\AvailableUntil(80399)]
    public const WALLTIME_FIRST = 1;

    #[Mago\AvailableSince(80400)]
    public const int WALLTIME_FIRST = 1;

    #[Mago\AvailableUntil(80399)]
    public const WALLTIME_LAST = 0;

    #[Mago\AvailableSince(80400)]
    public const int WALLTIME_LAST = 0;

    #[Mago\AvailableUntil(80399)]
    public const WALLTIME_NEXT_VALID = 2;

    #[Mago\AvailableSince(80400)]
    public const int WALLTIME_NEXT_VALID = 2;

    /** @tentative-return-type */
    public function add(int $field, int $value): bool {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function after(IntlCalendar $other): bool {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function before(IntlCalendar $other): bool {}

    /** @return bool */
    #[Mago\AvailableUntil(80399)]
    public function clear(?int $field = null) {}

    /**
     * @tentative-return-type
     * @return bool
     */
    #[Mago\AvailableSince(80400)]
    public function clear(?int $field = null): true {}

    private function __construct() {}

    /** @tentative-return-type */
    public static function createInstance(DateTimeZone|IntlTimeZone|null|string $timezone = null, ?string $locale = null): ?IntlCalendar {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function equals(IntlCalendar $other): bool {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function fieldDifference(float $timestamp, int $field): int|false {}

    /** @tentative-return-type */
    public static function fromDateTime(DateTime|string $datetime, ?string $locale = null): ?IntlCalendar {}

    /**
     * @return ($field is IntlCalendar::FIELD_* ? int : false)
     *
     * @pure
     * @tentative-return-type
     */
    public function get(int $field): int|false {}

    /**
     * @return ($field is IntlCalendar::FIELD_* ? int : false)
     *
     * @pure
     * @tentative-return-type
     */
    public function getActualMaximum(int $field): int|false {}

    /**
     * @return ($field is IntlCalendar::FIELD_* ? int : false)
     *
     * @pure
     * @tentative-return-type
     */
    public function getActualMinimum(int $field): int|false {}

    /**
     * @return string[]
     * @tentative-return-type
     */
    public static function getAvailableLocales(): array {}

    /**
     * @return (
     *   $dayOfWeek is IntlCalendar::DOW_MONDAY|IntlCalendar::DOW_TUESDAY|IntlCalendar::DOW_WEDNESDAY|IntlCalendar::DOW_THURSDAY|IntlCalendar::DOW_FRIDAY|IntlCalendar::DOW_SATURDAY|IntlCalendar::DOW_SUNDAY
     *   ? int
     *   : false
     * )
     *
     * @pure
     * @tentative-return-type
     */
    public function getDayOfWeekType(int $dayOfWeek): int|false {}

    /**
     * @return int|false An ICU error code indicating either success, failure or a warning.
     *
     * @pure
     * @tentative-return-type
     */
    public function getErrorCode(): int|false {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getErrorMessage(): string|false {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getFirstDayOfWeek(): int|false {}

    /**
     * @return ($field is IntlCalendar::FIELD_* ? int : false)
     *
     * @pure
     * @tentative-return-type
     */
    public function getGreatestMinimum(int $field): int|false {}

    /** @tentative-return-type */
    public static function getKeywordValuesForLocale(
        string $keyword,
        string $locale,
        bool $onlyCommon,
    ): IntlIterator|false {}

    /**
     * @return ($field is IntlCalendar::FIELD_* ? int : false)
     *
     * @pure
     * @tentative-return-type
     */
    public function getLeastMaximum(int $field): int|false {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getLocale(int $type): string|false {}

    /**
     * @return ($field is IntlCalendar::FIELD_* ? int : false)
     *
     * @pure
     * @tentative-return-type
     */
    public function getMaximum(int $field): int|false {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getMinimalDaysInFirstWeek(): int|false {}

    /**
     * @return ($field is IntlCalendar::FIELD_* ? int : false)
     *
     * @pure
     * @tentative-return-type
     */
    public function getMinimum(int $field): int|false {}

    /** @tentative-return-type */
    public static function getNow(): float {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getRepeatedWallTimeOption(): int {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getSkippedWallTimeOption(): int {}

    /**
     * @ignore-falsable-return
     *
     * @pure
     * @tentative-return-type
     */
    public function getTime(): float|false {}

    /**
     * @ignore-falsable-return
     *
     * @pure
     * @tentative-return-type
     */
    public function getTimeZone(): IntlTimeZone|false {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getType(): string {}

    /**
     * @return (
     *   $dayOfWeek is IntlCalendar::DOW_MONDAY|IntlCalendar::DOW_TUESDAY|IntlCalendar::DOW_WEDNESDAY|IntlCalendar::DOW_THURSDAY|IntlCalendar::DOW_FRIDAY|IntlCalendar::DOW_SATURDAY|IntlCalendar::DOW_SUNDAY
     *     ? int
     *     : false
     * )
     *
     * @pure
     * @tentative-return-type
     */
    public function getWeekendTransition(int $dayOfWeek): int|false {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function inDaylightTime(): bool {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function isEquivalentTo(IntlCalendar $other): bool {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function isLenient(): bool {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function isWeekend(?float $timestamp = null): bool {}

    /** @tentative-return-type */
    public function roll(int $field, $value): bool {}

    /** @tentative-return-type */
    public function isSet(int $field): bool {}

    /**
     * @param int $year
     * @param int $month
     * @param int $dayOfMonth
     * @param int $hour
     * @param int $minute
     * @param int $second
     *
     * @return bool
     */
    #[Mago\AvailableUntil(80399)]
    public function set(int $year, int $month, int $dayOfMonth = UNKNOWN, int $hour = UNKNOWN, int $minute = UNKNOWN, int $second = UNKNOWN) {}

    /**
     * @param int $year
     * @param int $month
     * @param int $dayOfMonth
     * @param int $hour
     * @param int $minute
     * @param int $second
     *
     * @return bool
     * @tentative-return-type
     */
    #[Mago\AvailableSince(80400)]
    public function set(int $year, int $month, int $dayOfMonth = UNKNOWN, int $hour = UNKNOWN, int $minute = UNKNOWN, int $second = UNKNOWN): true {}

    /** @return bool */
    #[Mago\AvailableUntil(80399)]
    public function setFirstDayOfWeek(int $dayOfWeek) {}

    /**
     * @tentative-return-type
     * @return bool
     */
    #[Mago\AvailableSince(80400)]
    public function setFirstDayOfWeek(int $dayOfWeek): true {}

    /** @return bool */
    #[Mago\AvailableUntil(80399)]
    public function setLenient(bool $lenient) {}

    /**
     * @tentative-return-type
     * @return bool
     */
    #[Mago\AvailableSince(80400)]
    public function setLenient(bool $lenient): true {}

    /** @return bool */
    #[Mago\AvailableUntil(80399)]
    public function setRepeatedWallTimeOption(int $option) {}

    /**
     * @tentative-return-type
     * @return bool
     */
    #[Mago\AvailableSince(80400)]
    public function setRepeatedWallTimeOption(int $option): true {}

    /** @return bool */
    #[Mago\AvailableUntil(80399)]
    public function setSkippedWallTimeOption(int $option) {}

    /**
     * @tentative-return-type
     * @return bool
     */
    #[Mago\AvailableSince(80400)]
    public function setSkippedWallTimeOption(int $option): true {}

    /** @tentative-return-type */
    public function setTime(float $timestamp): bool {}

    /** @tentative-return-type */
    public function setTimeZone(DateTimeZone|IntlTimeZone|null|string $timezone): bool {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function toDateTime(): DateTime|false {}

    /** @return bool */
    #[Mago\AvailableUntil(80399)]
    public function setMinimalDaysInFirstWeek(int $days) {}

    /**
     * @tentative-return-type
     * @return bool
     */
    #[Mago\AvailableSince(80400)]
    public function setMinimalDaysInFirstWeek(int $days): true {}

    #[Mago\AvailableSince(80300)]
    public function setDate(int $year, int $month, int $dayOfMonth): void {}

    #[Mago\AvailableSince(80300)]
    public function setDateTime(
        int $year,
        int $month,
        int $dayOfMonth,
        int $hour,
        int $minute,
        ?int $second = null,
    ): void {}
}

#[Mago\NotCloneable]
class IntlIterator implements Iterator
{
    /** @tentative-return-type */
    public function current(): mixed {}

    /** @tentative-return-type */
    public function key(): mixed {}

    /** @tentative-return-type */
    public function next(): void {}

    /** @tentative-return-type */
    public function rewind(): void {}

    /** @tentative-return-type */
    public function valid(): bool {}
}

class IntlException extends Exception {}

class IntlTimeZone
{
    #[Mago\AvailableUntil(80399)]
    public const DISPLAY_SHORT = 1;

    #[Mago\AvailableSince(80400)]
    public const int DISPLAY_SHORT = 1;

    #[Mago\AvailableUntil(80399)]
    public const DISPLAY_LONG = 2;

    #[Mago\AvailableSince(80400)]
    public const int DISPLAY_LONG = 2;

    #[Mago\AvailableUntil(80399)]
    public const DISPLAY_SHORT_GENERIC = 3;

    #[Mago\AvailableSince(80400)]
    public const int DISPLAY_SHORT_GENERIC = 3;

    #[Mago\AvailableUntil(80399)]
    public const DISPLAY_LONG_GENERIC = 4;

    #[Mago\AvailableSince(80400)]
    public const int DISPLAY_LONG_GENERIC = 4;

    #[Mago\AvailableUntil(80399)]
    public const DISPLAY_SHORT_GMT = 5;

    #[Mago\AvailableSince(80400)]
    public const int DISPLAY_SHORT_GMT = 5;

    #[Mago\AvailableUntil(80399)]
    public const DISPLAY_LONG_GMT = 6;

    #[Mago\AvailableSince(80400)]
    public const int DISPLAY_LONG_GMT = 6;

    #[Mago\AvailableUntil(80399)]
    public const DISPLAY_SHORT_COMMONLY_USED = 7;

    #[Mago\AvailableSince(80400)]
    public const int DISPLAY_SHORT_COMMONLY_USED = 7;

    #[Mago\AvailableUntil(80399)]
    public const DISPLAY_GENERIC_LOCATION = 8;

    #[Mago\AvailableSince(80400)]
    public const int DISPLAY_GENERIC_LOCATION = 8;

    #[Mago\AvailableUntil(80399)]
    public const TYPE_ANY = 0;

    #[Mago\AvailableSince(80400)]
    public const int TYPE_ANY = 0;

    #[Mago\AvailableUntil(80399)]
    public const TYPE_CANONICAL = 1;

    #[Mago\AvailableSince(80400)]
    public const int TYPE_CANONICAL = 1;

    #[Mago\AvailableUntil(80399)]
    public const TYPE_CANONICAL_LOCATION = 2;

    #[Mago\AvailableSince(80400)]
    public const int TYPE_CANONICAL_LOCATION = 2;

    private function __construct() {}

    /** @tentative-return-type */
    public static function countEquivalentIDs(string $timezoneId): int|false {}

    /** @tentative-return-type */
    public static function createDefault(): IntlTimeZone {}

    /** @tentative-return-type */
    #[Mago\AvailableUntil(80499)]
    public static function createEnumeration(mixed $countryOrRawOffset = null): IntlIterator|false {}

    /** @tentative-return-type */
    #[Mago\AvailableSince(80500)]
    public static function createEnumeration(string|int|null $countryOrRawOffset = null): IntlIterator|false {}

    /** @tentative-return-type */
    public static function createTimeZone(string $timezoneId): ?IntlTimeZone {}

    /** @tentative-return-type */
    public static function createTimeZoneIDEnumeration(
        int $type,
        ?string $region = null,
        ?int $rawOffset = null,
    ): IntlIterator|false {}

    /** @tentative-return-type */
    public static function fromDateTimeZone(DateTimeZone $timezone): ?IntlTimeZone {}

    /**
     * @param-out bool $isSystemId
     * @tentative-return-type
     */
    public static function getCanonicalID(string $timezoneId, &$isSystemId = null): string|false {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getDisplayName(bool $dst = false, int $style = 2, ?string $locale = null): string|false {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getDSTSavings(): int {}

    /** @tentative-return-type */
    public static function getEquivalentID(string $timezoneId, int $offset): string|false {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getErrorCode(): int|false {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getErrorMessage(): string|false {}

    /** @tentative-return-type */
    public static function getGMT(): IntlTimeZone {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getID(): string|false {}

    /**
     * @param-out int $rawOffset
     * @param-out int $dstOffset
     * @tentative-return-type
     */
    public function getOffset(float $timestamp, bool $local, &$rawOffset, &$dstOffset): bool {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getRawOffset(): int {}

    /** @tentative-return-type */
    public static function getRegion(string $timezoneId): string|false {}

    /** @tentative-return-type */
    public static function getTZDataVersion(): string|false {}

    /** @tentative-return-type */
    public static function getUnknown(): IntlTimeZone {}

    /** @tentative-return-type */
    public static function getWindowsID(string $timezoneId): string|false {}

    /** @tentative-return-type */
    public static function getIDForWindowsID(string $timezoneId, ?string $region = null): string|false {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function hasSameRules(IntlTimeZone $other): bool {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function toDateTimeZone(): DateTimeZone|false {}

    /**
     * @return bool
     * @tentative-return-type
     */
    public function useDaylightTime(): bool {}

    #[Mago\AvailableSince(80400)]
    public static function getIanaID(string $timezoneId): string|false {}
}

#[Mago\AvailableSince(80500)]
#[Mago\NotCloneable]
final class IntlListFormatter
{
    public const int TYPE_AND = 0;
    public const int TYPE_OR = 1;
    public const int TYPE_UNITS = 2;

    public const int WIDTH_WIDE = 0;
    public const int WIDTH_SHORT = 1;
    public const int WIDTH_NARROW = 2;

    public function __construct(
        string $locale,
        int $type = IntlListFormatter::TYPE_AND,
        int $width = IntlListFormatter::WIDTH_WIDE,
    ) {}

    public function format(array $strings): string|false {}

    public function getErrorCode(): int {}

    public function getErrorMessage(): string {}
}

#[Mago\NotCloneable]
#[Mago\AvailableSince(80600)]
final class IntlNumberRangeFormatter
{
    public const int COLLAPSE_AUTO = 0;
    public const int COLLAPSE_NONE = 1;
    public const int COLLAPSE_UNIT = 2;
    public const int COLLAPSE_ALL = 3;

    public const int IDENTITY_FALLBACK_SINGLE_VALUE = 0;
    public const int IDENTITY_FALLBACK_APPROXIMATELY_OR_SINGLE_VALUE = 1;
    public const int IDENTITY_FALLBACK_APPROXIMATELY = 2;
    public const int IDENTITY_FALLBACK_RANGE = 3;

    private function __construct() {}

    public static function createFromSkeleton(
        string $skeleton,
        string $locale,
        int $collapse,
        int $identityFallback,
    ): IntlNumberRangeFormatter {}

    public function format(int|float $start, int|float $end): string {}

    public function getErrorCode(): int {}

    public function getErrorMessage(): string {}
}

/**
 * @pure
 */
function collator_create(string $locale): ?Collator {}

/**
 * @pure
 */
function collator_compare(Collator $object, string $string1, string $string2): int|false {}

/**
 * @pure
 */
function collator_get_attribute(Collator $object, int $attribute): int|false {}

function collator_set_attribute(Collator $object, int $attribute, int $value): bool {}

/**
 * @pure
 */
function collator_get_strength(Collator $object): int {}

#[Mago\AvailableUntil(80399)]
function collator_set_strength(Collator $object, int $strength): bool {}

#[Mago\AvailableSince(80400)]
function collator_set_strength(Collator $object, int $strength): true {}

/**
 * @param-out string[] $array
 */
function collator_sort(Collator $object, array &$array, int $flags = 0): bool {}

/**
 * @param-out string[] $array
 */
function collator_sort_with_sort_keys(Collator $object, array &$array): bool {}

/**
 * @param-out string[] $array
 */
function collator_asort(Collator $object, array &$array, int $flags = 0): bool {}

/**
 * @pure
 */
function collator_get_locale(Collator $object, int $type): string|false {}

function collator_get_error_code(Collator $object): int|false {}

/**
 * @pure
 */
function collator_get_error_message(Collator $object): string|false {}

/**
 * @pure
 */
function collator_get_sort_key(Collator $object, string $string): string|false {}

/**
 * @pure
 */
function numfmt_create(string $locale, int $style, ?string $pattern = null): ?NumberFormatter {}

/**
 * @pure
 */
function numfmt_format(NumberFormatter $formatter, int|float $num, int $type = 0): string|false {}

/**
 * @param-out int $offset
 *
 * @pure
 */
function numfmt_parse(
    NumberFormatter $formatter,
    string $string,
    int $type = NumberFormatter::TYPE_DOUBLE,
    &$offset = null,
): int|float|false {}

/**
 * @pure
 */
function numfmt_format_currency(NumberFormatter $formatter, float $amount, string $currency): string|false {}

/**
 * @param-out string $currency
 * @param-out int $offset
 *
 * @return float|false
 */
function numfmt_parse_currency(NumberFormatter $formatter, string $string, &$currency, &$offset = null): float|false {}

function numfmt_set_attribute(NumberFormatter $formatter, int $attribute, int|float $value): bool {}

/**
 * @pure
 */
function numfmt_get_attribute(NumberFormatter $formatter, int $attribute): int|float|false {}

function numfmt_set_text_attribute(NumberFormatter $formatter, int $attribute, string $value): bool {}

/**
 * @pure
 */
function numfmt_get_text_attribute(NumberFormatter $formatter, int $attribute): string|false {}

function numfmt_set_symbol(NumberFormatter $formatter, int $symbol, string $value): bool {}

/**
 * @pure
 */
function numfmt_get_symbol(NumberFormatter $formatter, int $symbol): string|false {}

function numfmt_set_pattern(NumberFormatter $formatter, string $pattern): bool {}

/**
 * @pure
 */
function numfmt_get_pattern(NumberFormatter $formatter): string|false {}

/**
 * @pure
 */
function numfmt_get_locale(NumberFormatter $formatter, int $type = 0): string|false {}

function numfmt_get_error_code(NumberFormatter $formatter): int {}

function numfmt_get_error_message(NumberFormatter $formatter): string {}

/**
 * @pure
 */
function normalizer_normalize(string $string, int $form = Normalizer::FORM_C): string|false {}

/**
 * @pure
 */
function normalizer_is_normalized(string $string, int $form = Normalizer::FORM_C): bool {}

/**
 * @pure
 */
function locale_get_default(): string {}

#[Mago\AvailableUntil(80399)]
function locale_set_default(string $locale): bool {}

#[Mago\AvailableSince(80400)]
function locale_set_default(string $locale): true {}

/**
 * @pure
 */
function locale_get_primary_language(string $locale): ?string {}

#[Mago\AvailableSince(80500)]
function locale_add_likely_subtags(string $locale): string|false {}

#[Mago\AvailableSince(80500)]
function locale_minimize_subtags(string $locale): string|false {}

/**
 * @pure
 */
function locale_get_script(string $locale): ?string {}

/**
 * @pure
 */
function locale_get_region(string $locale): ?string {}

/**
 * @pure
 */
function locale_get_keywords(string $locale): array|false|null {}

/**
 * @pure
 */
function locale_get_display_script(string $locale, ?string $displayLocale = null): string|false {}

/**
 * @pure
 */
function locale_get_display_region(string $locale, ?string $displayLocale = null): string|false {}

/**
 * @pure
 */
function locale_get_display_name(string $locale, ?string $displayLocale = null): string|false {}

/**
 * @pure
 */
function locale_get_display_language(string $locale, ?string $displayLocale = null): string|false {}

/**
 * @pure
 */
function locale_get_display_variant(string $locale, ?string $displayLocale = null): string|false {}

/**
 * @pure
 */
#[Mago\AvailableSince(80600)]
function locale_get_display_keyword(string $keyword, ?string $displayLocale = null): string|false {}

/**
 * @pure
 */
#[Mago\AvailableSince(80600)]
function locale_get_display_keyword_value(
    string $locale,
    string $keyword,
    ?string $displayLocale = null,
): string|false {}

/**
 * @param string[] $subtags
 *
 * @pure
 */
function locale_compose(array $subtags): string|false {}

/**
 * @return string[]|null
 *
 * @pure
 */
function locale_parse(string $locale): ?array {}

/**
 * @pure
 */
function locale_get_all_variants(string $locale): ?array {}

/**
 * @pure
 */
function locale_filter_matches(string $languageTag, string $locale, bool $canonicalize = false): ?bool {}

/**
 * @pure
 */
function locale_canonicalize(string $locale): ?string {}

/**
 * @param string[] $languageTag
 *
 * @pure
 */
function locale_lookup(
    array $languageTag,
    string $locale,
    bool $canonicalize = false,
    ?string $defaultLocale = null,
): ?string {}

/**
 * @pure
 */
function locale_accept_from_http(string $header): string|false {}

/**
 * @pure
 */
#[Mago\AvailableSince(80500)]
function locale_is_right_to_left(string $locale): bool {}

/**
 * @pure
 */
function msgfmt_create(string $locale, string $pattern): ?MessageFormatter {}

/**
 * @pure
 */
function msgfmt_format(MessageFormatter $formatter, array $values): string|false {}

/**
 * @pure
 */
function msgfmt_format_message(string $locale, string $pattern, array $values): string|false {}

/**
 * @pure
 */
function msgfmt_parse(MessageFormatter $formatter, string $string): array|false {}

/**
 * @pure
 */
function msgfmt_parse_message(string $locale, string $pattern, string $message): array|false {}

/**
 * @return bool
 */
function msgfmt_set_pattern(MessageFormatter $formatter, string $pattern): bool {}

/**
 * @pure
 */
function msgfmt_get_pattern(MessageFormatter $formatter): string|false {}

/**
 * @pure
 */
function msgfmt_get_locale(MessageFormatter $formatter): string {}

function msgfmt_get_error_code(MessageFormatter $formatter): int {}

function msgfmt_get_error_message(MessageFormatter $formatter): string {}

/**
 * @param string|null $timezone
 *
 * @pure
 */
#[Mago\AvailableUntil(80099)]
function datefmt_create(
    ?string $locale,
    int $dateType,
    int $timeType,
    $timezone = null,
    IntlCalendar|int|null $calendar = null,
    ?string $pattern = null,
): ?IntlDateFormatter {}

/**
 * @param IntlTimeZone|DateTimeZone|string|null $timezone
 *
 * @pure
 */
#[Mago\AvailableSince(80100)]
#[Mago\AvailableUntil(80499)]
function datefmt_create(
    ?string $locale,
    int $dateType = 0,
    int $timeType = 0,
    $timezone = null,
    IntlCalendar|int|null $calendar = null,
    ?string $pattern = null,
): ?IntlDateFormatter {}

/**
 * @pure
 */
#[Mago\AvailableSince(80500)]
function datefmt_create(
    ?string $locale,
    int $dateType = 0,
    int $timeType = 0,
    IntlTimeZone|DateTimeZone|string|null $timezone = null,
    IntlCalendar|int|null $calendar = null,
    ?string $pattern = null,
): ?IntlDateFormatter {}

/**
 * @pure
 */
function datefmt_get_datetype(IntlDateFormatter $formatter): int|false {}

/**
 * @pure
 */
function datefmt_get_timetype(IntlDateFormatter $formatter): int|false {}

/**
 * @pure
 */
function datefmt_get_calendar(IntlDateFormatter $formatter): int|false {}

function datefmt_set_calendar(IntlDateFormatter $formatter, IntlCalendar|int|null $calendar): bool {}

/**
 * @pure
 */
function datefmt_get_locale(IntlDateFormatter $formatter, int $type = ULOC_ACTUAL_LOCALE): string|false {}

/**
 * @pure
 */
function datefmt_get_timezone_id(IntlDateFormatter $formatter): string|false {}

/**
 * @pure
 */
function datefmt_get_calendar_object(IntlDateFormatter $formatter): IntlCalendar|false|null {}

/**
 * @pure
 */
function datefmt_get_timezone(IntlDateFormatter $formatter): IntlTimeZone|false {}

/**
 * @param IntlTimeZone|DateTimeZone|string|null $timezone
 */
#[Mago\AvailableUntil(80299)]
function datefmt_set_timezone(IntlDateFormatter $formatter, $timezone): ?bool {}

/**
 * @param IntlTimeZone|DateTimeZone|string|null $timezone
 */
#[Mago\AvailableSince(80300)]
#[Mago\AvailableUntil(80499)]
function datefmt_set_timezone(IntlDateFormatter $formatter, $timezone): bool {}

#[Mago\AvailableSince(80500)]
function datefmt_set_timezone(IntlDateFormatter $formatter, IntlTimeZone|DateTimeZone|string|null $timezone): bool {}

/**
 * @pure
 */
function datefmt_get_pattern(IntlDateFormatter $formatter): string|false {}

function datefmt_set_pattern(IntlDateFormatter $formatter, string $pattern): bool {}

/**
 * @pure
 */
function datefmt_is_lenient(IntlDateFormatter $formatter): bool {}

function datefmt_set_lenient(IntlDateFormatter $formatter, bool $lenient): void {}

/**
 * @param object|array|string|int|float $datetime
 *
 * @pure
 */
function datefmt_format(IntlDateFormatter $formatter, $datetime): string|false {}

/**
 * @param IntlCalendar|DateTimeInterface $datetime
 * @param array|int|string|null $format
 *
 * @pure
 */
function datefmt_format_object($datetime, $format = null, ?string $locale = null): string|false {}

/**
 * @param-out int $offset
 */
function datefmt_parse(IntlDateFormatter $formatter, string $string, &$offset = null): int|float|false {}

function datefmt_localtime(IntlDateFormatter $formatter, string $string, &$offset = null): array|false {}

function datefmt_get_error_code(IntlDateFormatter $formatter): int {}

function datefmt_get_error_message(IntlDateFormatter $formatter): string {}

/**
 * @return int<0, max>|false|null
 *
 * @pure
 */
function grapheme_strlen(string $string): int|false|null {}

/**
 * @return int<0, max>|false
 *
 * @pure
 */
function grapheme_strpos(string $haystack, string $needle, int $offset = 0, #[Mago\AvailableSince(80500)] string $locale = ''): int|false {}

/**
 * @return int<0, max>|false
 *
 * @pure
 */
function grapheme_stripos(string $haystack, string $needle, int $offset = 0, #[Mago\AvailableSince(80500)] string $locale = ''): int|false {}

/**
 * @return int<0, max>|false
 *
 * @pure
 */
function grapheme_strrpos(string $haystack, string $needle, int $offset = 0, #[Mago\AvailableSince(80500)] string $locale = ''): int|false {}

/**
 * @return int<0, max>|false
 *
 * @pure
 */
function grapheme_strripos(string $haystack, string $needle, int $offset = 0, #[Mago\AvailableSince(80500)] string $locale = ''): int|false {}

/**
 * @pure
 */
function grapheme_substr(string $string, int $offset, ?int $length = null, #[Mago\AvailableSince(80500)] string $locale = ''): string|false {}

/**
 * @pure
 */
function grapheme_strstr(string $haystack, string $needle, bool $beforeNeedle = false, #[Mago\AvailableSince(80500)] string $locale = ''): string|false {}

/**
 * @pure
 */
function grapheme_stristr(string $haystack, string $needle, bool $beforeNeedle = false, #[Mago\AvailableSince(80500)] string $locale = ''): string|false {}

/**
 * @pure
 */
#[Mago\AvailableSince(80600)]
function grapheme_strrev(string $string): string|false {}

/**
 * @pure
 */
#[Mago\AvailableSince(80500)]
function grapheme_levenshtein(
    string $string1,
    string $string2,
    int $insertion_cost = 1,
    int $replacement_cost = 1,
    int $deletion_cost = 1,
    string $locale = '',
): int|false {}

/**
 * @param-out int $next
 */
function grapheme_extract(string $haystack, int $size, int $type = 0, int $offset = 0, &$next = null): string|false {}

/**
 * @param-out array $idna_info
 */
function idn_to_ascii(
    string $domain,
    int $flags = 0,
    int $variant = INTL_IDNA_VARIANT_UTS46,
    &$idna_info = null,
): string|false {}

/**
 * @param-out array $idna_info
 */
function idn_to_utf8(
    string $domain,
    int $flags = 0,
    int $variant = INTL_IDNA_VARIANT_UTS46,
    &$idna_info = null,
): string|false {}

/**
 * @pure
 */
#[Mago\AvailableUntil(80499)]
function intlcal_create_instance(
    $timezone = null,
    ?string $locale = null,
): ?IntlCalendar {}

/**
 * @pure
 */
#[Mago\AvailableSince(80500)]
function intlcal_create_instance(
    IntlTimeZone|DateTimeZone|string|null $timezone = null,
    ?string $locale = null,
): ?IntlCalendar {}

/**
 * @pure
 */
function intlcal_get_keyword_values_for_locale(string $keyword, string $locale, bool $onlyCommon): IntlIterator|false {}

function intlcal_get_now(): float {}

/**
 * @return string[]
 *
 * @pure
 */
function intlcal_get_available_locales(): array {}

/**
 * @pure
 */
function intlcal_get_time(IntlCalendar $calendar): float|false {}

function intlcal_set_time(IntlCalendar $calendar, float $timestamp): bool {}

function intlcal_add(IntlCalendar $calendar, int $field, int $value): bool {}

#[Mago\AvailableUntil(80499)]
function intlcal_set_time_zone(IntlCalendar $calendar, $timezone): bool {}

#[Mago\AvailableSince(80500)]
function intlcal_set_time_zone(IntlCalendar $calendar, IntlTimeZone|DateTimeZone|string|null $timezone): bool {}

/**
 * @pure
 */
function intlcal_after(IntlCalendar $calendar, IntlCalendar $other): bool {}

/**
 * @pure
 */
function intlcal_before(IntlCalendar $calendar, IntlCalendar $other): bool {}

#[Mago\AvailableUntil(80299)]
#[Deprecated(
    reason: 'use IntlCalendar::set(), IntlCalendar::setDate(), or IntlCalendar::setDateTime() instead',
    since: '8.4',
)]
function intlcal_set(
    IntlCalendar $calendar,
    int $year,
    int $month,
    int $dayOfMonth = UNKNOWN,
    int $hour = UNKNOWN,
    int $minute = UNKNOWN,
    int $second = UNKNOWN,
): bool {}

#[Mago\AvailableSince(80300)]
#[Deprecated(
    reason: 'use IntlCalendar::set(), IntlCalendar::setDate(), or IntlCalendar::setDateTime() instead',
    since: '8.4',
)]
function intlcal_set(
    IntlCalendar $calendar,
    int $year,
    int $month,
    int $dayOfMonth = UNKNOWN,
    int $hour = UNKNOWN,
    int $minute = UNKNOWN,
    int $second = UNKNOWN,
): true {}

function intlcal_roll(IntlCalendar $calendar, int $field, int|bool $value): bool {}

#[Mago\AvailableUntil(80299)]
function intlcal_clear(IntlCalendar $calendar, ?int $field = null): bool {}

#[Mago\AvailableSince(80300)]
function intlcal_clear(IntlCalendar $calendar, ?int $field = null): true {}

/**
 * @pure
 */
function intlcal_field_difference(IntlCalendar $calendar, float $timestamp, int $field): int|false {}

/**
 * @pure
 */
function intlcal_get_actual_maximum(IntlCalendar $calendar, int $field): int|false {}

/**
 * @pure
 */
function intlcal_get_actual_minimum(IntlCalendar $calendar, int $field): int|false {}

/**
 * @pure
 */
function intlcal_get_day_of_week_type(IntlCalendar $calendar, int $dayOfWeek): int|false {}

/**
 * @pure
 */
function intlcal_get_first_day_of_week(IntlCalendar $calendar): int|false {}

/**
 * @pure
 */
function intlcal_get(IntlCalendar $calendar, int $field): int|false {}

/**
 * @pure
 */
function intlcal_get_least_maximum(IntlCalendar $calendar, int $field): int|false {}

/**
 * @pure
 */
function intlcal_get_greatest_minimum(IntlCalendar $calendar, int $field): int|false {}

/**
 * @pure
 */
function intlcal_get_locale(IntlCalendar $calendar, int $type): string|false {}

/**
 * @pure
 */
function intlcal_get_minimal_days_in_first_week(IntlCalendar $calendar): int|false {}

/**
 * @pure
 */
function intlcal_get_minimum(IntlCalendar $calendar, int $field): int|false {}

/**
 * @pure
 */
function intlcal_get_time_zone(IntlCalendar $calendar): IntlTimeZone|false {}

/**
 * @pure
 */
function intlcal_get_type(IntlCalendar $calendar): string {}

/**
 * @pure
 */
function intlcal_get_weekend_transition(IntlCalendar $calendar, int $dayOfWeek): int|false {}

/**
 * @pure
 */
function intlcal_in_daylight_time(IntlCalendar $calendar): bool {}

/**
 * @pure
 */
function intlcal_is_lenient(IntlCalendar $calendar): bool {}

/**
 * @pure
 */
function intlcal_is_set(IntlCalendar $calendar, int $field): bool {}

/**
 * @pure
 */
function intlcal_get_maximum(IntlCalendar $calendar, int $field): false|int {}

/**
 * @pure
 */
function intlcal_is_equivalent_to(IntlCalendar $calendar, IntlCalendar $other): bool {}

/**
 * @pure
 */
function intlcal_is_weekend(IntlCalendar $calendar, ?float $timestamp = null): bool {}

#[Mago\AvailableUntil(80299)]
function intlcal_set_first_day_of_week(IntlCalendar $calendar, int $dayOfWeek): bool {}

#[Mago\AvailableSince(80300)]
function intlcal_set_first_day_of_week(IntlCalendar $calendar, int $dayOfWeek): true {}

#[Mago\AvailableUntil(80299)]
function intlcal_set_lenient(IntlCalendar $calendar, bool $lenient): bool {}

#[Mago\AvailableSince(80300)]
function intlcal_set_lenient(IntlCalendar $calendar, bool $lenient): true {}

/**
 * @pure
 */
function intlcal_get_repeated_wall_time_option(IntlCalendar $calendar): int {}

/**
 * @pure
 */
function intlcal_equals(IntlCalendar $calendar, IntlCalendar $other): bool {}

/**
 * @pure
 */
function intlcal_get_skipped_wall_time_option(IntlCalendar $calendar): int {}

#[Mago\AvailableUntil(80299)]
function intlcal_set_repeated_wall_time_option(IntlCalendar $calendar, int $option): bool {}

#[Mago\AvailableSince(80300)]
function intlcal_set_repeated_wall_time_option(IntlCalendar $calendar, int $option): true {}

#[Mago\AvailableUntil(80299)]
function intlcal_set_skipped_wall_time_option(IntlCalendar $calendar, int $option): bool {}

#[Mago\AvailableSince(80300)]
function intlcal_set_skipped_wall_time_option(IntlCalendar $calendar, int $option): true {}

/**
 * @pure
 */
function intlcal_from_date_time(DateTime|string $datetime, ?string $locale = null): ?IntlCalendar {}

/**
 * @pure
 */
function intlcal_to_date_time(IntlCalendar $calendar): DateTime|false {}

function intlcal_get_error_code(IntlCalendar $calendar): int|false {}

function intlcal_get_error_message(IntlCalendar $calendar): string|false {}

/**
 * @pure
 */
function intltz_count_equivalent_ids(string $timezoneId): int|false {}

/**
 * @param IntlTimeZone|string|int|float|null $countryOrRawOffset
 *
 * @pure
 */
#[Mago\AvailableUntil(80499)]
function intltz_create_enumeration($countryOrRawOffset = null): IntlIterator|false {}

/**
 * @pure
 */
#[Mago\AvailableSince(80500)]
function intltz_create_enumeration(string|int|null $countryOrRawOffset = null): IntlIterator|false {}

/**
 * @pure
 */
function intltz_create_time_zone(string $timezoneId): ?IntlTimeZone {}

/**
 * @pure
 */
function intltz_from_date_time_zone(DateTimeZone $timezone): ?IntlTimeZone {}

/**
 * @param-out bool $isSystemId
 *
 * @pure
 */
function intltz_get_canonical_id(string $timezoneId, &$isSystemId = null): string|false {}

/**
 * @pure
 */
function intltz_get_display_name(
    IntlTimeZone $timezone,
    bool $dst = false,
    int $style = 2,
    ?string $locale = null,
): string|false {}

/**
 * @pure
 */
function intltz_get_dst_savings(IntlTimeZone $timezone): int {}

/**
 * @pure
 */
function intltz_get_equivalent_id(string $timezoneId, int $offset): string|false {}

function intltz_get_error_code(IntlTimeZone $timezone): int|false {}

function intltz_get_error_message(IntlTimeZone $timezone): string|false {}

/**
 * @pure
 */
function intltz_get_id(IntlTimeZone $timezone): string|false {}

/**
 * @param-out int $rawOffset
 * @param-out int $dstOffset
 *
 * @pure
 */
function intltz_get_offset(IntlTimeZone $timezone, float $timestamp, bool $local, &$rawOffset, &$dstOffset): bool {}

/**
 * @pure
 */
function intltz_get_raw_offset(IntlTimeZone $timezone): int {}

/**
 * @pure
 */
function intltz_get_tz_data_version(): string|false {}

/**
 * @pure
 */
function intltz_has_same_rules(IntlTimeZone $timezone, IntlTimeZone $other): bool {}

/**
 * @pure
 */
function intltz_to_date_time_zone(IntlTimeZone $timezone): DateTimeZone|false {}

/**
 * @pure
 */
function intltz_use_daylight_time(IntlTimeZone $timezone): bool {}

/**
 * @param DateTimeZone|IntlTimeZone|string|int|null $timezoneOrYear
 * @param string|int|null $localeOrMonth
 * @param int $day
 * @param int $hour
 * @param int $minute
 * @param int $second
 *
 * @pure
 */
#[Deprecated(
    'use IntlGregorianCalendar::__construct(), IntlGregorianCalendar::createFromDate(), or IntlGregorianCalendar::createFromDateTime() instead', since: '8.4')]
function intlgregcal_create_instance(
    $timezoneOrYear = UNKNOWN,
    $localeOrMonth = UNKNOWN,
    $day = UNKNOWN,
    $hour = UNKNOWN,
    $minute = UNKNOWN,
    $second = UNKNOWN,
): ?IntlGregorianCalendar {}

function intlgregcal_set_gregorian_change(IntlGregorianCalendar $calendar, float $timestamp): bool {}

/**
 * @pure
 */
function intlgregcal_get_gregorian_change(IntlGregorianCalendar $calendar): float {}

/**
 * @pure
 */
function intlgregcal_is_leap_year(IntlGregorianCalendar $calendar, int $year): bool {}

function resourcebundle_create(?string $locale, ?string $bundle, bool $fallback = true): ?ResourceBundle {}

/**
 * @pure
 */
#[Mago\AvailableUntil(80399)]
function resourcebundle_get(ResourceBundle $bundle, $index, bool $fallback = true): mixed {}

/**
 * @pure
 */
#[Mago\AvailableSince(80400)]
function resourcebundle_get(ResourceBundle $bundle, string|int $index, bool $fallback = true): array|int|ResourceBundle|string|null {}

/**
 * @pure
 */
function resourcebundle_count(ResourceBundle $bundle): int {}

/**
 * @pure
 */
function resourcebundle_locales(string $bundle): array|false {}

function resourcebundle_get_error_code(ResourceBundle $bundle): int {}

function resourcebundle_get_error_message(ResourceBundle $bundle): string {}

/**
 * @pure
 */
function transliterator_create(string $id, int $direction = 0): ?Transliterator {}

/**
 * @pure
 */
function transliterator_create_from_rules(string $rules, int $direction = 0): ?Transliterator {}

/**
 * @return string[]|false
 *
 * @pure
 */
function transliterator_list_ids(): array|false {}

/**
 * @pure
 */
function transliterator_create_inverse(Transliterator $transliterator): ?Transliterator {}

/**
 * @pure
 */
function transliterator_transliterate(
    Transliterator|string $transliterator,
    string $string,
    int $start = 0,
    int $end = -1,
): string|false {}

#[Mago\AvailableUntil(80499)]
function transliterator_get_error_code(Transliterator $transliterator): int|false {}

#[Mago\AvailableSince(80500)]
function transliterator_get_error_code(Transliterator $transliterator): int {}

#[Mago\AvailableUntil(80499)]
function transliterator_get_error_message(Transliterator $transliterator): string|false {}

#[Mago\AvailableSince(80500)]
function transliterator_get_error_message(Transliterator $transliterator): string {}

function intl_get_error_code(): int {}

function intl_get_error_message(): string {}

/**
 * @pure
 */
function intl_is_failure(int $errorCode): bool {}

function intl_error_name(int $errorCode): string {}

/**
 * @pure
 */
function normalizer_get_raw_decomposition(string $string, int $form = Normalizer::FORM_C): ?string {}

/**
 * @pure
 */
function intltz_create_default(): IntlTimeZone {}

/**
 * @pure
 */
function intltz_get_gmt(): IntlTimeZone {}

/**
 * @pure
 */
function intltz_get_unknown(): IntlTimeZone {}

/**
 * @pure
 */
function intltz_create_time_zone_id_enumeration(
    int $type,
    ?string $region = null,
    ?int $rawOffset = null,
): IntlIterator|false {}

/**
 * @pure
 */
function intltz_get_region(string $timezoneId): string|false {}

#[Mago\AvailableUntil(80299)]
function intlcal_set_minimal_days_in_first_week(IntlCalendar $calendar, int $days): bool {}

#[Mago\AvailableSince(80300)]
function intlcal_set_minimal_days_in_first_week(IntlCalendar $calendar, int $days): true {}

function intltz_get_windows_id(string $timezoneId): string|false {}

function intltz_get_id_for_windows_id(string $timezoneId, ?string $region = null): string|false {}

#[Mago\AvailableSince(80400)]
function grapheme_str_split(string $string, int $length = 1): array|false {}

#[Mago\AvailableSince(80400)]
function intltz_get_iana_id(string $timezoneId): string|false {}

const INTL_MAX_LOCALE_LEN = 156;

const INTL_ICU_VERSION = '74.1';

const INTL_ICU_DATA_VERSION = '74.1';

const ULOC_ACTUAL_LOCALE = 0;

const ULOC_VALID_LOCALE = 1;

const GRAPHEME_EXTR_COUNT = 0;

const GRAPHEME_EXTR_MAXBYTES = 1;

const GRAPHEME_EXTR_MAXCHARS = 2;

const U_USING_FALLBACK_WARNING = -128;

const U_ERROR_WARNING_START = -128;

const U_USING_DEFAULT_WARNING = -127;

const U_SAFECLONE_ALLOCATED_WARNING = -126;

const U_STATE_OLD_WARNING = -125;

const U_STRING_NOT_TERMINATED_WARNING = -124;

const U_SORT_KEY_TOO_SHORT_WARNING = -123;

const U_AMBIGUOUS_ALIAS_WARNING = -122;

const U_DIFFERENT_UCA_VERSION = -121;

const U_ERROR_WARNING_LIMIT = -119;

const U_ZERO_ERROR = 0;

const U_ILLEGAL_ARGUMENT_ERROR = 1;

const U_MISSING_RESOURCE_ERROR = 2;

const U_INVALID_FORMAT_ERROR = 3;

const U_FILE_ACCESS_ERROR = 4;

const U_INTERNAL_PROGRAM_ERROR = 5;

const U_MESSAGE_PARSE_ERROR = 6;

const U_MEMORY_ALLOCATION_ERROR = 7;

const U_INDEX_OUTOFBOUNDS_ERROR = 8;

const U_PARSE_ERROR = 9;

const U_INVALID_CHAR_FOUND = 10;

const U_TRUNCATED_CHAR_FOUND = 11;

const U_ILLEGAL_CHAR_FOUND = 12;

const U_INVALID_TABLE_FORMAT = 13;

const U_INVALID_TABLE_FILE = 14;

const U_BUFFER_OVERFLOW_ERROR = 15;

const U_UNSUPPORTED_ERROR = 16;

const U_RESOURCE_TYPE_MISMATCH = 17;

const U_ILLEGAL_ESCAPE_SEQUENCE = 18;

const U_UNSUPPORTED_ESCAPE_SEQUENCE = 19;

const U_NO_SPACE_AVAILABLE = 20;

const U_CE_NOT_FOUND_ERROR = 21;

const U_PRIMARY_TOO_LONG_ERROR = 22;

const U_STATE_TOO_OLD_ERROR = 23;

const U_TOO_MANY_ALIASES_ERROR = 24;

const U_ENUM_OUT_OF_SYNC_ERROR = 25;

const U_INVARIANT_CONVERSION_ERROR = 26;

const U_INVALID_STATE_ERROR = 27;

const U_COLLATOR_VERSION_MISMATCH = 28;

const U_USELESS_COLLATOR_ERROR = 29;

const U_NO_WRITE_PERMISSION = 30;

const U_STANDARD_ERROR_LIMIT = 32;

const U_BAD_VARIABLE_DEFINITION = 65536;

const U_PARSE_ERROR_START = 65536;

const U_MALFORMED_RULE = 65537;

const U_MALFORMED_SET = 65538;

const U_MALFORMED_SYMBOL_REFERENCE = 65539;

const U_MALFORMED_UNICODE_ESCAPE = 65540;

const U_MALFORMED_VARIABLE_DEFINITION = 65541;

const U_MALFORMED_VARIABLE_REFERENCE = 65542;

const U_MISMATCHED_SEGMENT_DELIMITERS = 65543;

const U_MISPLACED_ANCHOR_START = 65544;

const U_MISPLACED_CURSOR_OFFSET = 65545;

const U_MISPLACED_QUANTIFIER = 65546;

const U_MISSING_OPERATOR = 65547;

const U_MISSING_SEGMENT_CLOSE = 65548;

const U_MULTIPLE_ANTE_CONTEXTS = 65549;

const U_MULTIPLE_CURSORS = 65550;

const U_MULTIPLE_POST_CONTEXTS = 65551;

const U_TRAILING_BACKSLASH = 65552;

const U_UNDEFINED_SEGMENT_REFERENCE = 65553;

const U_UNDEFINED_VARIABLE = 65554;

const U_UNQUOTED_SPECIAL = 65555;

const U_UNTERMINATED_QUOTE = 65556;

const U_RULE_MASK_ERROR = 65557;

const U_MISPLACED_COMPOUND_FILTER = 65558;

const U_MULTIPLE_COMPOUND_FILTERS = 65559;

const U_INVALID_RBT_SYNTAX = 65560;

const U_INVALID_PROPERTY_PATTERN = 65561;

const U_MALFORMED_PRAGMA = 65562;

const U_UNCLOSED_SEGMENT = 65563;

const U_ILLEGAL_CHAR_IN_SEGMENT = 65564;

const U_VARIABLE_RANGE_EXHAUSTED = 65565;

const U_VARIABLE_RANGE_OVERLAP = 65566;

const U_ILLEGAL_CHARACTER = 65567;

const U_INTERNAL_TRANSLITERATOR_ERROR = 65568;

const U_INVALID_ID = 65569;

const U_INVALID_FUNCTION = 65570;

const U_PARSE_ERROR_LIMIT = 65571;

const U_UNEXPECTED_TOKEN = 65792;

const U_FMT_PARSE_ERROR_START = 65792;

const U_MULTIPLE_DECIMAL_SEPARATORS = 65793;

#[Deprecated(since: '8.3')]
const U_MULTIPLE_DECIMAL_SEPERATORS = 65793;

const U_MULTIPLE_EXPONENTIAL_SYMBOLS = 65794;

const U_MALFORMED_EXPONENTIAL_PATTERN = 65795;

const U_MULTIPLE_PERCENT_SYMBOLS = 65796;

const U_MULTIPLE_PERMILL_SYMBOLS = 65797;

const U_MULTIPLE_PAD_SPECIFIERS = 65798;

const U_PATTERN_SYNTAX_ERROR = 65799;

const U_ILLEGAL_PAD_POSITION = 65800;

const U_UNMATCHED_BRACES = 65801;

const U_UNSUPPORTED_PROPERTY = 65802;

const U_UNSUPPORTED_ATTRIBUTE = 65803;

const U_FMT_PARSE_ERROR_LIMIT = 65812;

const U_BRK_INTERNAL_ERROR = 66048;

const U_BRK_ERROR_START = 66048;

const U_BRK_HEX_DIGITS_EXPECTED = 66049;

const U_BRK_SEMICOLON_EXPECTED = 66050;

const U_BRK_RULE_SYNTAX = 66051;

const U_BRK_UNCLOSED_SET = 66052;

const U_BRK_ASSIGN_ERROR = 66053;

const U_BRK_VARIABLE_REDFINITION = 66054;

const U_BRK_MISMATCHED_PAREN = 66055;

const U_BRK_NEW_LINE_IN_QUOTED_STRING = 66056;

const U_BRK_UNDEFINED_VARIABLE = 66057;

const U_BRK_INIT_ERROR = 66058;

const U_BRK_RULE_EMPTY_SET = 66059;

const U_BRK_UNRECOGNIZED_OPTION = 66060;

const U_BRK_MALFORMED_RULE_TAG = 66061;

const U_BRK_ERROR_LIMIT = 66062;

const U_REGEX_INTERNAL_ERROR = 66304;

const U_REGEX_ERROR_START = 66304;

const U_REGEX_RULE_SYNTAX = 66305;

const U_REGEX_INVALID_STATE = 66306;

const U_REGEX_BAD_ESCAPE_SEQUENCE = 66307;

const U_REGEX_PROPERTY_SYNTAX = 66308;

const U_REGEX_UNIMPLEMENTED = 66309;

const U_REGEX_MISMATCHED_PAREN = 66310;

const U_REGEX_NUMBER_TOO_BIG = 66311;

const U_REGEX_BAD_INTERVAL = 66312;

const U_REGEX_MAX_LT_MIN = 66313;

const U_REGEX_INVALID_BACK_REF = 66314;

const U_REGEX_INVALID_FLAG = 66315;

const U_REGEX_LOOK_BEHIND_LIMIT = 66316;

const U_REGEX_SET_CONTAINS_STRING = 66317;

const U_REGEX_ERROR_LIMIT = 66326;

const U_IDNA_PROHIBITED_ERROR = 66560;

const U_IDNA_ERROR_START = 66560;

const U_IDNA_UNASSIGNED_ERROR = 66561;

const U_IDNA_CHECK_BIDI_ERROR = 66562;

const U_IDNA_STD3_ASCII_RULES_ERROR = 66563;

const U_IDNA_ACE_PREFIX_ERROR = 66564;

const U_IDNA_VERIFICATION_ERROR = 66565;

const U_IDNA_LABEL_TOO_LONG_ERROR = 66566;

const U_IDNA_ZERO_LENGTH_LABEL_ERROR = 66567;

const U_IDNA_DOMAIN_NAME_TOO_LONG_ERROR = 66568;

const U_IDNA_ERROR_LIMIT = 66569;

const U_STRINGPREP_PROHIBITED_ERROR = 66560;

const U_STRINGPREP_UNASSIGNED_ERROR = 66561;

const U_STRINGPREP_CHECK_BIDI_ERROR = 66562;

const U_ERROR_LIMIT = 66818;

const IDNA_DEFAULT = 0;

const IDNA_ALLOW_UNASSIGNED = 1;

const IDNA_USE_STD3_RULES = 2;

const IDNA_CHECK_BIDI = 4;

const IDNA_CHECK_CONTEXTJ = 8;

const IDNA_NONTRANSITIONAL_TO_ASCII = 16;

const IDNA_NONTRANSITIONAL_TO_UNICODE = 32;

#[Mago\AvailableUntil(70499)]
const INTL_IDNA_VARIANT_2003 = 0;

const INTL_IDNA_VARIANT_UTS46 = 1;

const IDNA_ERROR_EMPTY_LABEL = 1;

const IDNA_ERROR_LABEL_TOO_LONG = 2;

const IDNA_ERROR_DOMAIN_NAME_TOO_LONG = 4;

const IDNA_ERROR_LEADING_HYPHEN = 8;

const IDNA_ERROR_HYPHEN_3_4 = 32;

const IDNA_ERROR_TRAILING_HYPHEN = 16;

const IDNA_ERROR_LEADING_COMBINING_MARK = 64;

const IDNA_ERROR_DISALLOWED = 128;

const IDNA_ERROR_PUNYCODE = 256;

const IDNA_ERROR_LABEL_HAS_DOT = 512;

const IDNA_ERROR_INVALID_ACE_LABEL = 1024;

const IDNA_ERROR_BIDI = 2048;

const IDNA_ERROR_CONTEXTJ = 4096;

class IntlBreakIterator implements IteratorAggregate
{
    #[Mago\AvailableUntil(80399)]
    public const DONE = -1;

    #[Mago\AvailableSince(80400)]
    public const int DONE = -1;

    #[Mago\AvailableUntil(80399)]
    public const WORD_NONE = 0;

    #[Mago\AvailableSince(80400)]
    public const int WORD_NONE = 0;

    #[Mago\AvailableUntil(80399)]
    public const WORD_NONE_LIMIT = 100;

    #[Mago\AvailableSince(80400)]
    public const int WORD_NONE_LIMIT = 100;

    #[Mago\AvailableUntil(80399)]
    public const WORD_NUMBER = 100;

    #[Mago\AvailableSince(80400)]
    public const int WORD_NUMBER = 100;

    #[Mago\AvailableUntil(80399)]
    public const WORD_NUMBER_LIMIT = 200;

    #[Mago\AvailableSince(80400)]
    public const int WORD_NUMBER_LIMIT = 200;

    #[Mago\AvailableUntil(80399)]
    public const WORD_LETTER = 200;

    #[Mago\AvailableSince(80400)]
    public const int WORD_LETTER = 200;

    #[Mago\AvailableUntil(80399)]
    public const WORD_LETTER_LIMIT = 300;

    #[Mago\AvailableSince(80400)]
    public const int WORD_LETTER_LIMIT = 300;

    #[Mago\AvailableUntil(80399)]
    public const WORD_KANA = 300;

    #[Mago\AvailableSince(80400)]
    public const int WORD_KANA = 300;

    #[Mago\AvailableUntil(80399)]
    public const WORD_KANA_LIMIT = 400;

    #[Mago\AvailableSince(80400)]
    public const int WORD_KANA_LIMIT = 400;

    #[Mago\AvailableUntil(80399)]
    public const WORD_IDEO = 400;

    #[Mago\AvailableSince(80400)]
    public const int WORD_IDEO = 400;

    #[Mago\AvailableUntil(80399)]
    public const WORD_IDEO_LIMIT = 500;

    #[Mago\AvailableSince(80400)]
    public const int WORD_IDEO_LIMIT = 500;

    #[Mago\AvailableUntil(80399)]
    public const LINE_SOFT = 0;

    #[Mago\AvailableSince(80400)]
    public const int LINE_SOFT = 0;

    #[Mago\AvailableUntil(80399)]
    public const LINE_SOFT_LIMIT = 100;

    #[Mago\AvailableSince(80400)]
    public const int LINE_SOFT_LIMIT = 100;

    #[Mago\AvailableUntil(80399)]
    public const LINE_HARD = 100;

    #[Mago\AvailableSince(80400)]
    public const int LINE_HARD = 100;

    #[Mago\AvailableUntil(80399)]
    public const LINE_HARD_LIMIT = 200;

    #[Mago\AvailableSince(80400)]
    public const int LINE_HARD_LIMIT = 200;

    #[Mago\AvailableUntil(80399)]
    public const SENTENCE_TERM = 0;

    #[Mago\AvailableSince(80400)]
    public const int SENTENCE_TERM = 0;

    #[Mago\AvailableUntil(80399)]
    public const SENTENCE_TERM_LIMIT = 100;

    #[Mago\AvailableSince(80400)]
    public const int SENTENCE_TERM_LIMIT = 100;

    #[Mago\AvailableUntil(80399)]
    public const SENTENCE_SEP = 100;

    #[Mago\AvailableSince(80400)]
    public const int SENTENCE_SEP = 100;

    #[Mago\AvailableUntil(80399)]
    public const SENTENCE_SEP_LIMIT = 200;

    #[Mago\AvailableSince(80400)]
    public const int SENTENCE_SEP_LIMIT = 200;

    private function __construct() {}

    /** @tentative-return-type */
    public static function createCharacterInstance(?string $locale = null): ?IntlBreakIterator {}

    /** @tentative-return-type */
    public static function createCodePointInstance(): IntlCodePointBreakIterator {}

    /** @tentative-return-type */
    public static function createLineInstance(?string $locale = null): ?IntlBreakIterator {}

    /** @tentative-return-type */
    public static function createSentenceInstance(?string $locale = null): ?IntlBreakIterator {}

    /** @tentative-return-type */
    public static function createTitleInstance(?string $locale = null): ?IntlBreakIterator {}

    /** @tentative-return-type */
    public static function createWordInstance(?string $locale = null): ?IntlBreakIterator {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function current(): int {}

    /** @tentative-return-type */
    public function first(): int {}

    /** @tentative-return-type */
    public function following(int $offset): int {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getErrorCode(): int {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getErrorMessage(): string {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getLocale(int $type): string|false {}

    /**
     * @param int $type
     *
     * @pure
     * @tentative-return-type
     */
    public function getPartsIterator(int $type = IntlPartsIterator::KEY_SEQUENTIAL): IntlPartsIterator {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getText(): ?string {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function isBoundary(int $offset): bool {}

    /** @tentative-return-type */
    public function last(): int {}

    /** @tentative-return-type */
    public function next(?int $offset = null): int {}

    /** @tentative-return-type */
    public function preceding(int $offset): int {}

    /** @tentative-return-type */
    public function previous(): int {}

    /** @tentative-return-type */
    #[Mago\AvailableUntil(80299)]
    public function setText(string $text): ?bool {}

    /**
     * @tentative-return-type
     * @return ?bool
     */
    #[Mago\AvailableSince(80300)]
    public function setText(string $text): bool {}

    /**
     * @pure
     */
    public function getIterator(): Iterator {}
}

class IntlRuleBasedBreakIterator extends IntlBreakIterator implements Traversable
{
    /**
     * @param string $rules
     * @param string $compiled
     *
     * @pure
     */
    public function __construct(string $rules, bool $compiled = false) {}

    /**
     * @param string|null $locale
     *
     * @return IntlRuleBasedBreakIterator
     * @tentative-return-type
     */
    public static function createCharacterInstance(?string $locale = null): IntlBreakIterator|null {}

    /**
     * @return IntlRuleBasedBreakIterator
     * @tentative-return-type
     */
    public static function createCodePointInstance(): IntlCodePointBreakIterator {}

    /**
     * @param string|null $locale
     *
     * @return IntlRuleBasedBreakIterator
     * @tentative-return-type
     */
    public static function createLineInstance(?string $locale = null): IntlBreakIterator|null {}

    /**
     * @param string|null $locale
     *
     * @return IntlRuleBasedBreakIterator
     * @tentative-return-type
     */
    public static function createSentenceInstance(?string $locale = null): IntlBreakIterator|null {}

    /**
     * @param string|null $locale
     *
     * @return IntlRuleBasedBreakIterator
     * @tentative-return-type
     */
    public static function createTitleInstance(?string $locale = null): IntlBreakIterator|null {}

    /**
     * @param string|null $locale
     *
     * @return IntlRuleBasedBreakIterator
     * @tentative-return-type
     */
    public static function createWordInstance(?string $locale = null): IntlBreakIterator|null {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getBinaryRules(): string|false {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getRules(): string|false {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getRuleStatus(): int {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getRuleStatusVec(): array|false {}
}

class IntlPartsIterator extends IntlIterator implements Iterator
{
    #[Mago\AvailableUntil(80399)]
    public const KEY_SEQUENTIAL = 0;

    #[Mago\AvailableSince(80400)]
    public const int KEY_SEQUENTIAL = 0;

    #[Mago\AvailableUntil(80399)]
    public const KEY_LEFT = 1;

    #[Mago\AvailableSince(80400)]
    public const int KEY_LEFT = 1;

    #[Mago\AvailableUntil(80399)]
    public const KEY_RIGHT = 2;

    #[Mago\AvailableSince(80400)]
    public const int KEY_RIGHT = 2;

    /**
     * @pure
     * @tentative-return-type
     */
    public function getBreakIterator(): IntlBreakIterator {}

    /** @tentative-return-type */
    #[Mago\AvailableSince(80100)]
    public function getRuleStatus(): int {}
}

class IntlCodePointBreakIterator extends IntlBreakIterator implements Traversable
{
    private function __construct() {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getLastCodePoint(): int {}
}

class UConverter
{
    #[Mago\AvailableUntil(80399)]
    public const REASON_UNASSIGNED = 0;

    #[Mago\AvailableSince(80400)]
    public const int REASON_UNASSIGNED = 0;

    #[Mago\AvailableUntil(80399)]
    public const REASON_ILLEGAL = 1;

    #[Mago\AvailableSince(80400)]
    public const int REASON_ILLEGAL = 1;

    #[Mago\AvailableUntil(80399)]
    public const REASON_IRREGULAR = 2;

    #[Mago\AvailableSince(80400)]
    public const int REASON_IRREGULAR = 2;

    #[Mago\AvailableUntil(80399)]
    public const REASON_RESET = 3;

    #[Mago\AvailableSince(80400)]
    public const int REASON_RESET = 3;

    #[Mago\AvailableUntil(80399)]
    public const REASON_CLOSE = 4;

    #[Mago\AvailableSince(80400)]
    public const int REASON_CLOSE = 4;

    #[Mago\AvailableUntil(80399)]
    public const REASON_CLONE = 5;

    #[Mago\AvailableSince(80400)]
    public const int REASON_CLONE = 5;

    #[Mago\AvailableUntil(80399)]
    public const UNSUPPORTED_CONVERTER = -1;

    #[Mago\AvailableSince(80400)]
    public const int UNSUPPORTED_CONVERTER = -1;

    #[Mago\AvailableUntil(80399)]
    public const SBCS = 0;

    #[Mago\AvailableSince(80400)]
    public const int SBCS = 0;

    #[Mago\AvailableUntil(80399)]
    public const DBCS = 1;

    #[Mago\AvailableSince(80400)]
    public const int DBCS = 1;

    #[Mago\AvailableUntil(80399)]
    public const MBCS = 2;

    #[Mago\AvailableSince(80400)]
    public const int MBCS = 2;

    #[Mago\AvailableUntil(80399)]
    public const LATIN_1 = 3;

    #[Mago\AvailableSince(80400)]
    public const int LATIN_1 = 3;

    #[Mago\AvailableUntil(80399)]
    public const UTF8 = 4;

    #[Mago\AvailableSince(80400)]
    public const int UTF8 = 4;

    #[Mago\AvailableUntil(80399)]
    public const UTF16_BigEndian = 5;

    #[Mago\AvailableSince(80400)]
    public const int UTF16_BigEndian = 5;

    #[Mago\AvailableUntil(80399)]
    public const UTF16_LittleEndian = 6;

    #[Mago\AvailableSince(80400)]
    public const int UTF16_LittleEndian = 6;

    #[Mago\AvailableUntil(80399)]
    public const UTF32_BigEndian = 7;

    #[Mago\AvailableSince(80400)]
    public const int UTF32_BigEndian = 7;

    #[Mago\AvailableUntil(80399)]
    public const UTF32_LittleEndian = 8;

    #[Mago\AvailableSince(80400)]
    public const int UTF32_LittleEndian = 8;

    #[Mago\AvailableUntil(80399)]
    public const EBCDIC_STATEFUL = 9;

    #[Mago\AvailableSince(80400)]
    public const int EBCDIC_STATEFUL = 9;

    #[Mago\AvailableUntil(80399)]
    public const ISO_2022 = 10;

    #[Mago\AvailableSince(80400)]
    public const int ISO_2022 = 10;

    #[Mago\AvailableUntil(80399)]
    public const LMBCS_1 = 11;

    #[Mago\AvailableSince(80400)]
    public const int LMBCS_1 = 11;

    #[Mago\AvailableUntil(80399)]
    public const LMBCS_2 = 12;

    #[Mago\AvailableSince(80400)]
    public const int LMBCS_2 = 12;

    #[Mago\AvailableUntil(80399)]
    public const LMBCS_3 = 13;

    #[Mago\AvailableSince(80400)]
    public const int LMBCS_3 = 13;

    #[Mago\AvailableUntil(80399)]
    public const LMBCS_4 = 14;

    #[Mago\AvailableSince(80400)]
    public const int LMBCS_4 = 14;

    #[Mago\AvailableUntil(80399)]
    public const LMBCS_5 = 15;

    #[Mago\AvailableSince(80400)]
    public const int LMBCS_5 = 15;

    #[Mago\AvailableUntil(80399)]
    public const LMBCS_6 = 16;

    #[Mago\AvailableSince(80400)]
    public const int LMBCS_6 = 16;

    #[Mago\AvailableUntil(80399)]
    public const LMBCS_8 = 17;

    #[Mago\AvailableSince(80400)]
    public const int LMBCS_8 = 17;

    #[Mago\AvailableUntil(80399)]
    public const LMBCS_11 = 18;

    #[Mago\AvailableSince(80400)]
    public const int LMBCS_11 = 18;

    #[Mago\AvailableUntil(80399)]
    public const LMBCS_16 = 19;

    #[Mago\AvailableSince(80400)]
    public const int LMBCS_16 = 19;

    #[Mago\AvailableUntil(80399)]
    public const LMBCS_17 = 20;

    #[Mago\AvailableSince(80400)]
    public const int LMBCS_17 = 20;

    #[Mago\AvailableUntil(80399)]
    public const LMBCS_18 = 21;

    #[Mago\AvailableSince(80400)]
    public const int LMBCS_18 = 21;

    #[Mago\AvailableUntil(80399)]
    public const LMBCS_19 = 22;

    #[Mago\AvailableSince(80400)]
    public const int LMBCS_19 = 22;

    #[Mago\AvailableUntil(80399)]
    public const LMBCS_LAST = 22;

    #[Mago\AvailableSince(80400)]
    public const int LMBCS_LAST = 22;

    #[Mago\AvailableUntil(80399)]
    public const HZ = 23;

    #[Mago\AvailableSince(80400)]
    public const int HZ = 23;

    #[Mago\AvailableUntil(80399)]
    public const SCSU = 24;

    #[Mago\AvailableSince(80400)]
    public const int SCSU = 24;

    #[Mago\AvailableUntil(80399)]
    public const ISCII = 25;

    #[Mago\AvailableSince(80400)]
    public const int ISCII = 25;

    #[Mago\AvailableUntil(80399)]
    public const US_ASCII = 26;

    #[Mago\AvailableSince(80400)]
    public const int US_ASCII = 26;

    #[Mago\AvailableUntil(80399)]
    public const UTF7 = 27;

    #[Mago\AvailableSince(80400)]
    public const int UTF7 = 27;

    #[Mago\AvailableUntil(80399)]
    public const BOCU1 = 28;

    #[Mago\AvailableSince(80400)]
    public const int BOCU1 = 28;

    #[Mago\AvailableUntil(80399)]
    public const UTF16 = 29;

    #[Mago\AvailableSince(80400)]
    public const int UTF16 = 29;

    #[Mago\AvailableUntil(80399)]
    public const UTF32 = 30;

    #[Mago\AvailableSince(80400)]
    public const int UTF32 = 30;

    #[Mago\AvailableUntil(80399)]
    public const CESU8 = 31;

    #[Mago\AvailableSince(80400)]
    public const int CESU8 = 31;

    #[Mago\AvailableUntil(80399)]
    public const IMAP_MAILBOX = 32;

    #[Mago\AvailableSince(80400)]
    public const int IMAP_MAILBOX = 32;

    /**
     * @pure
     */
    public function __construct(?string $destination_encoding = null, ?string $source_encoding = null) {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function convert(string $str, bool $reverse = false): string|false {}

    /**
     * @param-out int $error
     * @tentative-return-type
     */
    public function fromUCallback(int $reason, array $source, int $codePoint, &$error): array|string|int|null {}

    /** @tentative-return-type */
    public static function getAliases(string $name): array|false|null {}

    /** @tentative-return-type */
    public static function getAvailable(): array {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getDestinationEncoding(): string|false|null {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getDestinationType(): int|false|null {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getErrorCode(): int {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getErrorMessage(): ?string {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getSourceEncoding(): string|false|null {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getSourceType(): int|false|null {}

    /**
     * @pure
     * @tentative-return-type
     */
    public static function getStandards(): ?array {}

    /**
     * @pure
     * @tentative-return-type
     */
    public function getSubstChars(): string|false|null {}

    /**
     * @pure
     * @tentative-return-type
     */
    public static function reasonText(int $reason): string {}

    /** @tentative-return-type */
    public function setDestinationEncoding(string $encoding): bool {}

    /** @tentative-return-type */
    public function setSourceEncoding(string $encoding): bool {}

    /** @tentative-return-type */
    public function setSubstChars(string $chars): bool {}

    /**
     * @param-out int $error
     * @tentative-return-type
     */
    public function toUCallback(int $reason, string $source, string $codeUnits, &$error): array|string|int|null {}

    /** @tentative-return-type */
    public static function transcode(
        string $str,
        string $toEncoding,
        string $fromEncoding,
        ?array $options = null,
    ): string|false {}
}

class IntlChar
{
    /** @var non-empty-string */
    #[Mago\AvailableUntil(80399)]
    public const UNICODE_VERSION = '16.0';

    /** @var non-empty-string */
    #[Mago\AvailableSince(80400)]
    public const string UNICODE_VERSION = '16.0';

    #[Mago\AvailableUntil(80399)]
    public const CODEPOINT_MIN = 0;

    #[Mago\AvailableSince(80400)]
    public const int CODEPOINT_MIN = 0;

    #[Mago\AvailableUntil(80399)]
    public const CODEPOINT_MAX = 1114111;

    #[Mago\AvailableSince(80400)]
    public const int CODEPOINT_MAX = 1114111;

    #[Mago\AvailableUntil(80399)]
    public const FOLD_CASE_DEFAULT = 0;

    #[Mago\AvailableSince(80400)]
    public const int FOLD_CASE_DEFAULT = 0;

    #[Mago\AvailableUntil(80399)]
    public const FOLD_CASE_EXCLUDE_SPECIAL_I = 1;

    #[Mago\AvailableSince(80400)]
    public const int FOLD_CASE_EXCLUDE_SPECIAL_I = 1;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_ALPHABETIC = 0;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_ALPHABETIC = 0;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_BINARY_START = 0;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_BINARY_START = 0;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_ASCII_HEX_DIGIT = 1;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_ASCII_HEX_DIGIT = 1;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_BIDI_CONTROL = 2;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_BIDI_CONTROL = 2;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_BIDI_MIRRORED = 3;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_BIDI_MIRRORED = 3;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_DASH = 4;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_DASH = 4;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_DEFAULT_IGNORABLE_CODE_POINT = 5;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_DEFAULT_IGNORABLE_CODE_POINT = 5;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_DEPRECATED = 6;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_DEPRECATED = 6;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_DIACRITIC = 7;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_DIACRITIC = 7;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_EXTENDER = 8;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_EXTENDER = 8;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_FULL_COMPOSITION_EXCLUSION = 9;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_FULL_COMPOSITION_EXCLUSION = 9;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_GRAPHEME_BASE = 10;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_GRAPHEME_BASE = 10;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_GRAPHEME_EXTEND = 11;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_GRAPHEME_EXTEND = 11;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_GRAPHEME_LINK = 12;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_GRAPHEME_LINK = 12;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_HEX_DIGIT = 13;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_HEX_DIGIT = 13;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_HYPHEN = 14;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_HYPHEN = 14;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_ID_CONTINUE = 15;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_ID_CONTINUE = 15;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_ID_START = 16;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_ID_START = 16;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_IDEOGRAPHIC = 17;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_IDEOGRAPHIC = 17;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_IDS_BINARY_OPERATOR = 18;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_IDS_BINARY_OPERATOR = 18;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_IDS_TRINARY_OPERATOR = 19;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_IDS_TRINARY_OPERATOR = 19;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_JOIN_CONTROL = 20;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_JOIN_CONTROL = 20;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_LOGICAL_ORDER_EXCEPTION = 21;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_LOGICAL_ORDER_EXCEPTION = 21;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_LOWERCASE = 22;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_LOWERCASE = 22;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_MATH = 23;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_MATH = 23;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_NONCHARACTER_CODE_POINT = 24;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_NONCHARACTER_CODE_POINT = 24;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_QUOTATION_MARK = 25;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_QUOTATION_MARK = 25;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_RADICAL = 26;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_RADICAL = 26;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_SOFT_DOTTED = 27;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_SOFT_DOTTED = 27;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_TERMINAL_PUNCTUATION = 28;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_TERMINAL_PUNCTUATION = 28;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_UNIFIED_IDEOGRAPH = 29;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_UNIFIED_IDEOGRAPH = 29;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_UPPERCASE = 30;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_UPPERCASE = 30;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_WHITE_SPACE = 31;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_WHITE_SPACE = 31;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_XID_CONTINUE = 32;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_XID_CONTINUE = 32;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_XID_START = 33;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_XID_START = 33;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_CASE_SENSITIVE = 34;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_CASE_SENSITIVE = 34;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_S_TERM = 35;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_S_TERM = 35;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_VARIATION_SELECTOR = 36;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_VARIATION_SELECTOR = 36;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_NFD_INERT = 37;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_NFD_INERT = 37;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_NFKD_INERT = 38;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_NFKD_INERT = 38;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_NFC_INERT = 39;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_NFC_INERT = 39;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_NFKC_INERT = 40;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_NFKC_INERT = 40;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_SEGMENT_STARTER = 41;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_SEGMENT_STARTER = 41;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_PATTERN_SYNTAX = 42;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_PATTERN_SYNTAX = 42;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_PATTERN_WHITE_SPACE = 43;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_PATTERN_WHITE_SPACE = 43;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_POSIX_ALNUM = 44;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_POSIX_ALNUM = 44;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_POSIX_BLANK = 45;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_POSIX_BLANK = 45;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_POSIX_GRAPH = 46;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_POSIX_GRAPH = 46;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_POSIX_PRINT = 47;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_POSIX_PRINT = 47;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_POSIX_XDIGIT = 48;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_POSIX_XDIGIT = 48;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_CASED = 49;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_CASED = 49;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_CASE_IGNORABLE = 50;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_CASE_IGNORABLE = 50;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_CHANGES_WHEN_LOWERCASED = 51;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_CHANGES_WHEN_LOWERCASED = 51;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_CHANGES_WHEN_UPPERCASED = 52;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_CHANGES_WHEN_UPPERCASED = 52;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_CHANGES_WHEN_TITLECASED = 53;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_CHANGES_WHEN_TITLECASED = 53;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_CHANGES_WHEN_CASEFOLDED = 54;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_CHANGES_WHEN_CASEFOLDED = 54;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_CHANGES_WHEN_CASEMAPPED = 55;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_CHANGES_WHEN_CASEMAPPED = 55;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_CHANGES_WHEN_NFKC_CASEFOLDED = 56;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_CHANGES_WHEN_NFKC_CASEFOLDED = 56;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_BINARY_LIMIT = 65;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_BINARY_LIMIT = 65;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_BIDI_CLASS = 4096;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_BIDI_CLASS = 4096;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_INT_START = 4096;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_INT_START = 4096;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_BLOCK = 4097;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_BLOCK = 4097;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_CANONICAL_COMBINING_CLASS = 4098;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_CANONICAL_COMBINING_CLASS = 4098;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_DECOMPOSITION_TYPE = 4099;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_DECOMPOSITION_TYPE = 4099;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_EAST_ASIAN_WIDTH = 4100;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_EAST_ASIAN_WIDTH = 4100;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_GENERAL_CATEGORY = 4101;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_GENERAL_CATEGORY = 4101;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_JOINING_GROUP = 4102;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_JOINING_GROUP = 4102;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_JOINING_TYPE = 4103;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_JOINING_TYPE = 4103;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_LINE_BREAK = 4104;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_LINE_BREAK = 4104;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_NUMERIC_TYPE = 4105;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_NUMERIC_TYPE = 4105;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_SCRIPT = 4106;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_SCRIPT = 4106;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_HANGUL_SYLLABLE_TYPE = 4107;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_HANGUL_SYLLABLE_TYPE = 4107;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_NFD_QUICK_CHECK = 4108;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_NFD_QUICK_CHECK = 4108;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_NFKD_QUICK_CHECK = 4109;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_NFKD_QUICK_CHECK = 4109;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_NFC_QUICK_CHECK = 4110;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_NFC_QUICK_CHECK = 4110;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_NFKC_QUICK_CHECK = 4111;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_NFKC_QUICK_CHECK = 4111;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_LEAD_CANONICAL_COMBINING_CLASS = 4112;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_LEAD_CANONICAL_COMBINING_CLASS = 4112;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_TRAIL_CANONICAL_COMBINING_CLASS = 4113;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_TRAIL_CANONICAL_COMBINING_CLASS = 4113;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_GRAPHEME_CLUSTER_BREAK = 4114;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_GRAPHEME_CLUSTER_BREAK = 4114;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_SENTENCE_BREAK = 4115;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_SENTENCE_BREAK = 4115;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_WORD_BREAK = 4116;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_WORD_BREAK = 4116;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_BIDI_PAIRED_BRACKET_TYPE = 4117;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_BIDI_PAIRED_BRACKET_TYPE = 4117;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_INT_LIMIT = 4121;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_INT_LIMIT = 4121;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_GENERAL_CATEGORY_MASK = 8192;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_GENERAL_CATEGORY_MASK = 8192;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_MASK_START = 8192;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_MASK_START = 8192;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_MASK_LIMIT = 8193;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_MASK_LIMIT = 8193;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_NUMERIC_VALUE = 12288;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_NUMERIC_VALUE = 12288;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_DOUBLE_START = 12288;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_DOUBLE_START = 12288;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_DOUBLE_LIMIT = 12289;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_DOUBLE_LIMIT = 12289;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_AGE = 16384;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_AGE = 16384;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_STRING_START = 16384;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_STRING_START = 16384;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_BIDI_MIRRORING_GLYPH = 16385;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_BIDI_MIRRORING_GLYPH = 16385;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_CASE_FOLDING = 16386;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_CASE_FOLDING = 16386;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_ISO_COMMENT = 16387;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_ISO_COMMENT = 16387;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_LOWERCASE_MAPPING = 16388;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_LOWERCASE_MAPPING = 16388;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_NAME = 16389;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_NAME = 16389;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_SIMPLE_CASE_FOLDING = 16390;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_SIMPLE_CASE_FOLDING = 16390;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_SIMPLE_LOWERCASE_MAPPING = 16391;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_SIMPLE_LOWERCASE_MAPPING = 16391;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_SIMPLE_TITLECASE_MAPPING = 16392;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_SIMPLE_TITLECASE_MAPPING = 16392;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_SIMPLE_UPPERCASE_MAPPING = 16393;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_SIMPLE_UPPERCASE_MAPPING = 16393;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_TITLECASE_MAPPING = 16394;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_TITLECASE_MAPPING = 16394;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_UNICODE_1_NAME = 16395;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_UNICODE_1_NAME = 16395;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_UPPERCASE_MAPPING = 16396;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_UPPERCASE_MAPPING = 16396;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_BIDI_PAIRED_BRACKET = 16397;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_BIDI_PAIRED_BRACKET = 16397;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_STRING_LIMIT = 16398;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_STRING_LIMIT = 16398;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_SCRIPT_EXTENSIONS = 28672;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_SCRIPT_EXTENSIONS = 28672;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_OTHER_PROPERTY_START = 28672;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_OTHER_PROPERTY_START = 28672;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_OTHER_PROPERTY_LIMIT = 28673;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_OTHER_PROPERTY_LIMIT = 28673;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_INVALID_CODE = -1;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_INVALID_CODE = -1;

    #[Mago\AvailableUntil(80399)]
    public const CHAR_CATEGORY_UNASSIGNED = 0;

    #[Mago\AvailableSince(80400)]
    public const int CHAR_CATEGORY_UNASSIGNED = 0;

    #[Mago\AvailableUntil(80399)]
    public const CHAR_CATEGORY_GENERAL_OTHER_TYPES = 0;

    #[Mago\AvailableSince(80400)]
    public const int CHAR_CATEGORY_GENERAL_OTHER_TYPES = 0;

    #[Mago\AvailableUntil(80399)]
    public const CHAR_CATEGORY_UPPERCASE_LETTER = 1;

    #[Mago\AvailableSince(80400)]
    public const int CHAR_CATEGORY_UPPERCASE_LETTER = 1;

    #[Mago\AvailableUntil(80399)]
    public const CHAR_CATEGORY_LOWERCASE_LETTER = 2;

    #[Mago\AvailableSince(80400)]
    public const int CHAR_CATEGORY_LOWERCASE_LETTER = 2;

    #[Mago\AvailableUntil(80399)]
    public const CHAR_CATEGORY_TITLECASE_LETTER = 3;

    #[Mago\AvailableSince(80400)]
    public const int CHAR_CATEGORY_TITLECASE_LETTER = 3;

    #[Mago\AvailableUntil(80399)]
    public const CHAR_CATEGORY_MODIFIER_LETTER = 4;

    #[Mago\AvailableSince(80400)]
    public const int CHAR_CATEGORY_MODIFIER_LETTER = 4;

    #[Mago\AvailableUntil(80399)]
    public const CHAR_CATEGORY_OTHER_LETTER = 5;

    #[Mago\AvailableSince(80400)]
    public const int CHAR_CATEGORY_OTHER_LETTER = 5;

    #[Mago\AvailableUntil(80399)]
    public const CHAR_CATEGORY_NON_SPACING_MARK = 6;

    #[Mago\AvailableSince(80400)]
    public const int CHAR_CATEGORY_NON_SPACING_MARK = 6;

    #[Mago\AvailableUntil(80399)]
    public const CHAR_CATEGORY_ENCLOSING_MARK = 7;

    #[Mago\AvailableSince(80400)]
    public const int CHAR_CATEGORY_ENCLOSING_MARK = 7;

    #[Mago\AvailableUntil(80399)]
    public const CHAR_CATEGORY_COMBINING_SPACING_MARK = 8;

    #[Mago\AvailableSince(80400)]
    public const int CHAR_CATEGORY_COMBINING_SPACING_MARK = 8;

    #[Mago\AvailableUntil(80399)]
    public const CHAR_CATEGORY_DECIMAL_DIGIT_NUMBER = 9;

    #[Mago\AvailableSince(80400)]
    public const int CHAR_CATEGORY_DECIMAL_DIGIT_NUMBER = 9;

    #[Mago\AvailableUntil(80399)]
    public const CHAR_CATEGORY_LETTER_NUMBER = 10;

    #[Mago\AvailableSince(80400)]
    public const int CHAR_CATEGORY_LETTER_NUMBER = 10;

    #[Mago\AvailableUntil(80399)]
    public const CHAR_CATEGORY_OTHER_NUMBER = 11;

    #[Mago\AvailableSince(80400)]
    public const int CHAR_CATEGORY_OTHER_NUMBER = 11;

    #[Mago\AvailableUntil(80399)]
    public const CHAR_CATEGORY_SPACE_SEPARATOR = 12;

    #[Mago\AvailableSince(80400)]
    public const int CHAR_CATEGORY_SPACE_SEPARATOR = 12;

    #[Mago\AvailableUntil(80399)]
    public const CHAR_CATEGORY_LINE_SEPARATOR = 13;

    #[Mago\AvailableSince(80400)]
    public const int CHAR_CATEGORY_LINE_SEPARATOR = 13;

    #[Mago\AvailableUntil(80399)]
    public const CHAR_CATEGORY_PARAGRAPH_SEPARATOR = 14;

    #[Mago\AvailableSince(80400)]
    public const int CHAR_CATEGORY_PARAGRAPH_SEPARATOR = 14;

    #[Mago\AvailableUntil(80399)]
    public const CHAR_CATEGORY_CONTROL_CHAR = 15;

    #[Mago\AvailableSince(80400)]
    public const int CHAR_CATEGORY_CONTROL_CHAR = 15;

    #[Mago\AvailableUntil(80399)]
    public const CHAR_CATEGORY_FORMAT_CHAR = 16;

    #[Mago\AvailableSince(80400)]
    public const int CHAR_CATEGORY_FORMAT_CHAR = 16;

    #[Mago\AvailableUntil(80399)]
    public const CHAR_CATEGORY_PRIVATE_USE_CHAR = 17;

    #[Mago\AvailableSince(80400)]
    public const int CHAR_CATEGORY_PRIVATE_USE_CHAR = 17;

    #[Mago\AvailableUntil(80399)]
    public const CHAR_CATEGORY_SURROGATE = 18;

    #[Mago\AvailableSince(80400)]
    public const int CHAR_CATEGORY_SURROGATE = 18;

    #[Mago\AvailableUntil(80399)]
    public const CHAR_CATEGORY_DASH_PUNCTUATION = 19;

    #[Mago\AvailableSince(80400)]
    public const int CHAR_CATEGORY_DASH_PUNCTUATION = 19;

    #[Mago\AvailableUntil(80399)]
    public const CHAR_CATEGORY_START_PUNCTUATION = 20;

    #[Mago\AvailableSince(80400)]
    public const int CHAR_CATEGORY_START_PUNCTUATION = 20;

    #[Mago\AvailableUntil(80399)]
    public const CHAR_CATEGORY_END_PUNCTUATION = 21;

    #[Mago\AvailableSince(80400)]
    public const int CHAR_CATEGORY_END_PUNCTUATION = 21;

    #[Mago\AvailableUntil(80399)]
    public const CHAR_CATEGORY_CONNECTOR_PUNCTUATION = 22;

    #[Mago\AvailableSince(80400)]
    public const int CHAR_CATEGORY_CONNECTOR_PUNCTUATION = 22;

    #[Mago\AvailableUntil(80399)]
    public const CHAR_CATEGORY_OTHER_PUNCTUATION = 23;

    #[Mago\AvailableSince(80400)]
    public const int CHAR_CATEGORY_OTHER_PUNCTUATION = 23;

    #[Mago\AvailableUntil(80399)]
    public const CHAR_CATEGORY_MATH_SYMBOL = 24;

    #[Mago\AvailableSince(80400)]
    public const int CHAR_CATEGORY_MATH_SYMBOL = 24;

    #[Mago\AvailableUntil(80399)]
    public const CHAR_CATEGORY_CURRENCY_SYMBOL = 25;

    #[Mago\AvailableSince(80400)]
    public const int CHAR_CATEGORY_CURRENCY_SYMBOL = 25;

    #[Mago\AvailableUntil(80399)]
    public const CHAR_CATEGORY_MODIFIER_SYMBOL = 26;

    #[Mago\AvailableSince(80400)]
    public const int CHAR_CATEGORY_MODIFIER_SYMBOL = 26;

    #[Mago\AvailableUntil(80399)]
    public const CHAR_CATEGORY_OTHER_SYMBOL = 27;

    #[Mago\AvailableSince(80400)]
    public const int CHAR_CATEGORY_OTHER_SYMBOL = 27;

    #[Mago\AvailableUntil(80399)]
    public const CHAR_CATEGORY_INITIAL_PUNCTUATION = 28;

    #[Mago\AvailableSince(80400)]
    public const int CHAR_CATEGORY_INITIAL_PUNCTUATION = 28;

    #[Mago\AvailableUntil(80399)]
    public const CHAR_CATEGORY_FINAL_PUNCTUATION = 29;

    #[Mago\AvailableSince(80400)]
    public const int CHAR_CATEGORY_FINAL_PUNCTUATION = 29;

    #[Mago\AvailableUntil(80399)]
    public const CHAR_CATEGORY_CHAR_CATEGORY_COUNT = 30;

    #[Mago\AvailableSince(80400)]
    public const int CHAR_CATEGORY_CHAR_CATEGORY_COUNT = 30;

    #[Mago\AvailableUntil(80399)]
    public const CHAR_DIRECTION_LEFT_TO_RIGHT = 0;

    #[Mago\AvailableSince(80400)]
    public const int CHAR_DIRECTION_LEFT_TO_RIGHT = 0;

    #[Mago\AvailableUntil(80399)]
    public const CHAR_DIRECTION_RIGHT_TO_LEFT = 1;

    #[Mago\AvailableSince(80400)]
    public const int CHAR_DIRECTION_RIGHT_TO_LEFT = 1;

    #[Mago\AvailableUntil(80399)]
    public const CHAR_DIRECTION_EUROPEAN_NUMBER = 2;

    #[Mago\AvailableSince(80400)]
    public const int CHAR_DIRECTION_EUROPEAN_NUMBER = 2;

    #[Mago\AvailableUntil(80399)]
    public const CHAR_DIRECTION_EUROPEAN_NUMBER_SEPARATOR = 3;

    #[Mago\AvailableSince(80400)]
    public const int CHAR_DIRECTION_EUROPEAN_NUMBER_SEPARATOR = 3;

    #[Mago\AvailableUntil(80399)]
    public const CHAR_DIRECTION_EUROPEAN_NUMBER_TERMINATOR = 4;

    #[Mago\AvailableSince(80400)]
    public const int CHAR_DIRECTION_EUROPEAN_NUMBER_TERMINATOR = 4;

    #[Mago\AvailableUntil(80399)]
    public const CHAR_DIRECTION_ARABIC_NUMBER = 5;

    #[Mago\AvailableSince(80400)]
    public const int CHAR_DIRECTION_ARABIC_NUMBER = 5;

    #[Mago\AvailableUntil(80399)]
    public const CHAR_DIRECTION_COMMON_NUMBER_SEPARATOR = 6;

    #[Mago\AvailableSince(80400)]
    public const int CHAR_DIRECTION_COMMON_NUMBER_SEPARATOR = 6;

    #[Mago\AvailableUntil(80399)]
    public const CHAR_DIRECTION_BLOCK_SEPARATOR = 7;

    #[Mago\AvailableSince(80400)]
    public const int CHAR_DIRECTION_BLOCK_SEPARATOR = 7;

    #[Mago\AvailableUntil(80399)]
    public const CHAR_DIRECTION_SEGMENT_SEPARATOR = 8;

    #[Mago\AvailableSince(80400)]
    public const int CHAR_DIRECTION_SEGMENT_SEPARATOR = 8;

    #[Mago\AvailableUntil(80399)]
    public const CHAR_DIRECTION_WHITE_SPACE_NEUTRAL = 9;

    #[Mago\AvailableSince(80400)]
    public const int CHAR_DIRECTION_WHITE_SPACE_NEUTRAL = 9;

    #[Mago\AvailableUntil(80399)]
    public const CHAR_DIRECTION_OTHER_NEUTRAL = 10;

    #[Mago\AvailableSince(80400)]
    public const int CHAR_DIRECTION_OTHER_NEUTRAL = 10;

    #[Mago\AvailableUntil(80399)]
    public const CHAR_DIRECTION_LEFT_TO_RIGHT_EMBEDDING = 11;

    #[Mago\AvailableSince(80400)]
    public const int CHAR_DIRECTION_LEFT_TO_RIGHT_EMBEDDING = 11;

    #[Mago\AvailableUntil(80399)]
    public const CHAR_DIRECTION_LEFT_TO_RIGHT_OVERRIDE = 12;

    #[Mago\AvailableSince(80400)]
    public const int CHAR_DIRECTION_LEFT_TO_RIGHT_OVERRIDE = 12;

    #[Mago\AvailableUntil(80399)]
    public const CHAR_DIRECTION_RIGHT_TO_LEFT_ARABIC = 13;

    #[Mago\AvailableSince(80400)]
    public const int CHAR_DIRECTION_RIGHT_TO_LEFT_ARABIC = 13;

    #[Mago\AvailableUntil(80399)]
    public const CHAR_DIRECTION_RIGHT_TO_LEFT_EMBEDDING = 14;

    #[Mago\AvailableSince(80400)]
    public const int CHAR_DIRECTION_RIGHT_TO_LEFT_EMBEDDING = 14;

    #[Mago\AvailableUntil(80399)]
    public const CHAR_DIRECTION_RIGHT_TO_LEFT_OVERRIDE = 15;

    #[Mago\AvailableSince(80400)]
    public const int CHAR_DIRECTION_RIGHT_TO_LEFT_OVERRIDE = 15;

    #[Mago\AvailableUntil(80399)]
    public const CHAR_DIRECTION_POP_DIRECTIONAL_FORMAT = 16;

    #[Mago\AvailableSince(80400)]
    public const int CHAR_DIRECTION_POP_DIRECTIONAL_FORMAT = 16;

    #[Mago\AvailableUntil(80399)]
    public const CHAR_DIRECTION_DIR_NON_SPACING_MARK = 17;

    #[Mago\AvailableSince(80400)]
    public const int CHAR_DIRECTION_DIR_NON_SPACING_MARK = 17;

    #[Mago\AvailableUntil(80399)]
    public const CHAR_DIRECTION_BOUNDARY_NEUTRAL = 18;

    #[Mago\AvailableSince(80400)]
    public const int CHAR_DIRECTION_BOUNDARY_NEUTRAL = 18;

    #[Mago\AvailableUntil(80399)]
    public const CHAR_DIRECTION_FIRST_STRONG_ISOLATE = 19;

    #[Mago\AvailableSince(80400)]
    public const int CHAR_DIRECTION_FIRST_STRONG_ISOLATE = 19;

    #[Mago\AvailableUntil(80399)]
    public const CHAR_DIRECTION_LEFT_TO_RIGHT_ISOLATE = 20;

    #[Mago\AvailableSince(80400)]
    public const int CHAR_DIRECTION_LEFT_TO_RIGHT_ISOLATE = 20;

    #[Mago\AvailableUntil(80399)]
    public const CHAR_DIRECTION_RIGHT_TO_LEFT_ISOLATE = 21;

    #[Mago\AvailableSince(80400)]
    public const int CHAR_DIRECTION_RIGHT_TO_LEFT_ISOLATE = 21;

    #[Mago\AvailableUntil(80399)]
    public const CHAR_DIRECTION_POP_DIRECTIONAL_ISOLATE = 22;

    #[Mago\AvailableSince(80400)]
    public const int CHAR_DIRECTION_POP_DIRECTIONAL_ISOLATE = 22;

    #[Mago\AvailableUntil(80399)]
    public const CHAR_DIRECTION_CHAR_DIRECTION_COUNT = 23;

    #[Mago\AvailableSince(80400)]
    public const int CHAR_DIRECTION_CHAR_DIRECTION_COUNT = 23;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_NO_BLOCK = 0;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_NO_BLOCK = 0;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_BASIC_LATIN = 1;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_BASIC_LATIN = 1;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_LATIN_1_SUPPLEMENT = 2;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_LATIN_1_SUPPLEMENT = 2;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_LATIN_EXTENDED_A = 3;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_LATIN_EXTENDED_A = 3;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_LATIN_EXTENDED_B = 4;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_LATIN_EXTENDED_B = 4;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_IPA_EXTENSIONS = 5;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_IPA_EXTENSIONS = 5;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_SPACING_MODIFIER_LETTERS = 6;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_SPACING_MODIFIER_LETTERS = 6;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_COMBINING_DIACRITICAL_MARKS = 7;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_COMBINING_DIACRITICAL_MARKS = 7;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_GREEK = 8;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_GREEK = 8;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_CYRILLIC = 9;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_CYRILLIC = 9;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_ARMENIAN = 10;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_ARMENIAN = 10;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_HEBREW = 11;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_HEBREW = 11;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_ARABIC = 12;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_ARABIC = 12;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_SYRIAC = 13;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_SYRIAC = 13;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_THAANA = 14;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_THAANA = 14;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_DEVANAGARI = 15;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_DEVANAGARI = 15;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_BENGALI = 16;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_BENGALI = 16;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_GURMUKHI = 17;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_GURMUKHI = 17;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_GUJARATI = 18;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_GUJARATI = 18;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_ORIYA = 19;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_ORIYA = 19;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_TAMIL = 20;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_TAMIL = 20;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_TELUGU = 21;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_TELUGU = 21;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_KANNADA = 22;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_KANNADA = 22;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_MALAYALAM = 23;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_MALAYALAM = 23;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_SINHALA = 24;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_SINHALA = 24;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_THAI = 25;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_THAI = 25;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_LAO = 26;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_LAO = 26;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_TIBETAN = 27;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_TIBETAN = 27;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_MYANMAR = 28;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_MYANMAR = 28;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_GEORGIAN = 29;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_GEORGIAN = 29;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_HANGUL_JAMO = 30;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_HANGUL_JAMO = 30;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_ETHIOPIC = 31;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_ETHIOPIC = 31;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_CHEROKEE = 32;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_CHEROKEE = 32;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_UNIFIED_CANADIAN_ABORIGINAL_SYLLABICS = 33;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_UNIFIED_CANADIAN_ABORIGINAL_SYLLABICS = 33;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_OGHAM = 34;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_OGHAM = 34;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_RUNIC = 35;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_RUNIC = 35;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_KHMER = 36;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_KHMER = 36;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_MONGOLIAN = 37;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_MONGOLIAN = 37;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_LATIN_EXTENDED_ADDITIONAL = 38;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_LATIN_EXTENDED_ADDITIONAL = 38;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_GREEK_EXTENDED = 39;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_GREEK_EXTENDED = 39;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_GENERAL_PUNCTUATION = 40;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_GENERAL_PUNCTUATION = 40;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_SUPERSCRIPTS_AND_SUBSCRIPTS = 41;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_SUPERSCRIPTS_AND_SUBSCRIPTS = 41;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_CURRENCY_SYMBOLS = 42;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_CURRENCY_SYMBOLS = 42;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_COMBINING_MARKS_FOR_SYMBOLS = 43;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_COMBINING_MARKS_FOR_SYMBOLS = 43;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_LETTERLIKE_SYMBOLS = 44;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_LETTERLIKE_SYMBOLS = 44;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_NUMBER_FORMS = 45;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_NUMBER_FORMS = 45;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_ARROWS = 46;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_ARROWS = 46;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_MATHEMATICAL_OPERATORS = 47;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_MATHEMATICAL_OPERATORS = 47;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_MISCELLANEOUS_TECHNICAL = 48;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_MISCELLANEOUS_TECHNICAL = 48;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_CONTROL_PICTURES = 49;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_CONTROL_PICTURES = 49;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_OPTICAL_CHARACTER_RECOGNITION = 50;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_OPTICAL_CHARACTER_RECOGNITION = 50;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_ENCLOSED_ALPHANUMERICS = 51;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_ENCLOSED_ALPHANUMERICS = 51;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_BOX_DRAWING = 52;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_BOX_DRAWING = 52;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_BLOCK_ELEMENTS = 53;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_BLOCK_ELEMENTS = 53;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_GEOMETRIC_SHAPES = 54;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_GEOMETRIC_SHAPES = 54;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_MISCELLANEOUS_SYMBOLS = 55;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_MISCELLANEOUS_SYMBOLS = 55;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_DINGBATS = 56;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_DINGBATS = 56;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_BRAILLE_PATTERNS = 57;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_BRAILLE_PATTERNS = 57;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_CJK_RADICALS_SUPPLEMENT = 58;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_CJK_RADICALS_SUPPLEMENT = 58;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_KANGXI_RADICALS = 59;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_KANGXI_RADICALS = 59;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_IDEOGRAPHIC_DESCRIPTION_CHARACTERS = 60;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_IDEOGRAPHIC_DESCRIPTION_CHARACTERS = 60;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_CJK_SYMBOLS_AND_PUNCTUATION = 61;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_CJK_SYMBOLS_AND_PUNCTUATION = 61;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_HIRAGANA = 62;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_HIRAGANA = 62;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_KATAKANA = 63;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_KATAKANA = 63;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_BOPOMOFO = 64;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_BOPOMOFO = 64;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_HANGUL_COMPATIBILITY_JAMO = 65;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_HANGUL_COMPATIBILITY_JAMO = 65;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_KANBUN = 66;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_KANBUN = 66;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_BOPOMOFO_EXTENDED = 67;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_BOPOMOFO_EXTENDED = 67;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_ENCLOSED_CJK_LETTERS_AND_MONTHS = 68;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_ENCLOSED_CJK_LETTERS_AND_MONTHS = 68;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_CJK_COMPATIBILITY = 69;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_CJK_COMPATIBILITY = 69;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_CJK_UNIFIED_IDEOGRAPHS_EXTENSION_A = 70;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_CJK_UNIFIED_IDEOGRAPHS_EXTENSION_A = 70;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_CJK_UNIFIED_IDEOGRAPHS = 71;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_CJK_UNIFIED_IDEOGRAPHS = 71;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_YI_SYLLABLES = 72;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_YI_SYLLABLES = 72;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_YI_RADICALS = 73;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_YI_RADICALS = 73;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_HANGUL_SYLLABLES = 74;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_HANGUL_SYLLABLES = 74;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_HIGH_SURROGATES = 75;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_HIGH_SURROGATES = 75;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_HIGH_PRIVATE_USE_SURROGATES = 76;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_HIGH_PRIVATE_USE_SURROGATES = 76;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_LOW_SURROGATES = 77;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_LOW_SURROGATES = 77;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_PRIVATE_USE_AREA = 78;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_PRIVATE_USE_AREA = 78;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_PRIVATE_USE = 78;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_PRIVATE_USE = 78;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_CJK_COMPATIBILITY_IDEOGRAPHS = 79;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_CJK_COMPATIBILITY_IDEOGRAPHS = 79;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_ALPHABETIC_PRESENTATION_FORMS = 80;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_ALPHABETIC_PRESENTATION_FORMS = 80;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_ARABIC_PRESENTATION_FORMS_A = 81;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_ARABIC_PRESENTATION_FORMS_A = 81;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_COMBINING_HALF_MARKS = 82;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_COMBINING_HALF_MARKS = 82;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_CJK_COMPATIBILITY_FORMS = 83;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_CJK_COMPATIBILITY_FORMS = 83;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_SMALL_FORM_VARIANTS = 84;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_SMALL_FORM_VARIANTS = 84;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_ARABIC_PRESENTATION_FORMS_B = 85;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_ARABIC_PRESENTATION_FORMS_B = 85;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_SPECIALS = 86;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_SPECIALS = 86;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_HALFWIDTH_AND_FULLWIDTH_FORMS = 87;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_HALFWIDTH_AND_FULLWIDTH_FORMS = 87;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_OLD_ITALIC = 88;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_OLD_ITALIC = 88;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_GOTHIC = 89;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_GOTHIC = 89;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_DESERET = 90;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_DESERET = 90;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_BYZANTINE_MUSICAL_SYMBOLS = 91;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_BYZANTINE_MUSICAL_SYMBOLS = 91;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_MUSICAL_SYMBOLS = 92;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_MUSICAL_SYMBOLS = 92;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_MATHEMATICAL_ALPHANUMERIC_SYMBOLS = 93;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_MATHEMATICAL_ALPHANUMERIC_SYMBOLS = 93;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_CJK_UNIFIED_IDEOGRAPHS_EXTENSION_B = 94;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_CJK_UNIFIED_IDEOGRAPHS_EXTENSION_B = 94;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_CJK_COMPATIBILITY_IDEOGRAPHS_SUPPLEMENT = 95;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_CJK_COMPATIBILITY_IDEOGRAPHS_SUPPLEMENT = 95;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_TAGS = 96;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_TAGS = 96;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_CYRILLIC_SUPPLEMENT = 97;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_CYRILLIC_SUPPLEMENT = 97;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_CYRILLIC_SUPPLEMENTARY = 97;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_CYRILLIC_SUPPLEMENTARY = 97;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_TAGALOG = 98;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_TAGALOG = 98;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_HANUNOO = 99;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_HANUNOO = 99;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_BUHID = 100;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_BUHID = 100;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_TAGBANWA = 101;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_TAGBANWA = 101;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_MISCELLANEOUS_MATHEMATICAL_SYMBOLS_A = 102;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_MISCELLANEOUS_MATHEMATICAL_SYMBOLS_A = 102;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_SUPPLEMENTAL_ARROWS_A = 103;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_SUPPLEMENTAL_ARROWS_A = 103;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_SUPPLEMENTAL_ARROWS_B = 104;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_SUPPLEMENTAL_ARROWS_B = 104;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_MISCELLANEOUS_MATHEMATICAL_SYMBOLS_B = 105;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_MISCELLANEOUS_MATHEMATICAL_SYMBOLS_B = 105;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_SUPPLEMENTAL_MATHEMATICAL_OPERATORS = 106;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_SUPPLEMENTAL_MATHEMATICAL_OPERATORS = 106;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_KATAKANA_PHONETIC_EXTENSIONS = 107;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_KATAKANA_PHONETIC_EXTENSIONS = 107;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_VARIATION_SELECTORS = 108;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_VARIATION_SELECTORS = 108;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_SUPPLEMENTARY_PRIVATE_USE_AREA_A = 109;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_SUPPLEMENTARY_PRIVATE_USE_AREA_A = 109;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_SUPPLEMENTARY_PRIVATE_USE_AREA_B = 110;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_SUPPLEMENTARY_PRIVATE_USE_AREA_B = 110;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_LIMBU = 111;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_LIMBU = 111;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_TAI_LE = 112;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_TAI_LE = 112;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_KHMER_SYMBOLS = 113;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_KHMER_SYMBOLS = 113;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_PHONETIC_EXTENSIONS = 114;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_PHONETIC_EXTENSIONS = 114;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_MISCELLANEOUS_SYMBOLS_AND_ARROWS = 115;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_MISCELLANEOUS_SYMBOLS_AND_ARROWS = 115;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_YIJING_HEXAGRAM_SYMBOLS = 116;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_YIJING_HEXAGRAM_SYMBOLS = 116;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_LINEAR_B_SYLLABARY = 117;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_LINEAR_B_SYLLABARY = 117;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_LINEAR_B_IDEOGRAMS = 118;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_LINEAR_B_IDEOGRAMS = 118;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_AEGEAN_NUMBERS = 119;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_AEGEAN_NUMBERS = 119;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_UGARITIC = 120;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_UGARITIC = 120;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_SHAVIAN = 121;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_SHAVIAN = 121;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_OSMANYA = 122;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_OSMANYA = 122;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_CYPRIOT_SYLLABARY = 123;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_CYPRIOT_SYLLABARY = 123;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_TAI_XUAN_JING_SYMBOLS = 124;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_TAI_XUAN_JING_SYMBOLS = 124;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_VARIATION_SELECTORS_SUPPLEMENT = 125;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_VARIATION_SELECTORS_SUPPLEMENT = 125;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_ANCIENT_GREEK_MUSICAL_NOTATION = 126;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_ANCIENT_GREEK_MUSICAL_NOTATION = 126;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_ANCIENT_GREEK_NUMBERS = 127;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_ANCIENT_GREEK_NUMBERS = 127;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_ARABIC_SUPPLEMENT = 128;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_ARABIC_SUPPLEMENT = 128;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_BUGINESE = 129;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_BUGINESE = 129;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_CJK_STROKES = 130;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_CJK_STROKES = 130;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_COMBINING_DIACRITICAL_MARKS_SUPPLEMENT = 131;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_COMBINING_DIACRITICAL_MARKS_SUPPLEMENT = 131;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_COPTIC = 132;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_COPTIC = 132;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_ETHIOPIC_EXTENDED = 133;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_ETHIOPIC_EXTENDED = 133;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_ETHIOPIC_SUPPLEMENT = 134;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_ETHIOPIC_SUPPLEMENT = 134;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_GEORGIAN_SUPPLEMENT = 135;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_GEORGIAN_SUPPLEMENT = 135;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_GLAGOLITIC = 136;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_GLAGOLITIC = 136;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_KHAROSHTHI = 137;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_KHAROSHTHI = 137;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_MODIFIER_TONE_LETTERS = 138;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_MODIFIER_TONE_LETTERS = 138;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_NEW_TAI_LUE = 139;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_NEW_TAI_LUE = 139;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_OLD_PERSIAN = 140;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_OLD_PERSIAN = 140;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_PHONETIC_EXTENSIONS_SUPPLEMENT = 141;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_PHONETIC_EXTENSIONS_SUPPLEMENT = 141;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_SUPPLEMENTAL_PUNCTUATION = 142;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_SUPPLEMENTAL_PUNCTUATION = 142;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_SYLOTI_NAGRI = 143;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_SYLOTI_NAGRI = 143;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_TIFINAGH = 144;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_TIFINAGH = 144;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_VERTICAL_FORMS = 145;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_VERTICAL_FORMS = 145;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_NKO = 146;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_NKO = 146;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_BALINESE = 147;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_BALINESE = 147;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_LATIN_EXTENDED_C = 148;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_LATIN_EXTENDED_C = 148;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_LATIN_EXTENDED_D = 149;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_LATIN_EXTENDED_D = 149;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_PHAGS_PA = 150;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_PHAGS_PA = 150;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_PHOENICIAN = 151;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_PHOENICIAN = 151;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_CUNEIFORM = 152;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_CUNEIFORM = 152;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_CUNEIFORM_NUMBERS_AND_PUNCTUATION = 153;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_CUNEIFORM_NUMBERS_AND_PUNCTUATION = 153;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_COUNTING_ROD_NUMERALS = 154;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_COUNTING_ROD_NUMERALS = 154;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_SUNDANESE = 155;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_SUNDANESE = 155;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_LEPCHA = 156;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_LEPCHA = 156;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_OL_CHIKI = 157;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_OL_CHIKI = 157;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_CYRILLIC_EXTENDED_A = 158;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_CYRILLIC_EXTENDED_A = 158;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_VAI = 159;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_VAI = 159;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_CYRILLIC_EXTENDED_B = 160;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_CYRILLIC_EXTENDED_B = 160;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_SAURASHTRA = 161;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_SAURASHTRA = 161;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_KAYAH_LI = 162;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_KAYAH_LI = 162;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_REJANG = 163;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_REJANG = 163;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_CHAM = 164;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_CHAM = 164;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_ANCIENT_SYMBOLS = 165;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_ANCIENT_SYMBOLS = 165;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_PHAISTOS_DISC = 166;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_PHAISTOS_DISC = 166;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_LYCIAN = 167;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_LYCIAN = 167;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_CARIAN = 168;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_CARIAN = 168;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_LYDIAN = 169;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_LYDIAN = 169;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_MAHJONG_TILES = 170;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_MAHJONG_TILES = 170;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_DOMINO_TILES = 171;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_DOMINO_TILES = 171;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_SAMARITAN = 172;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_SAMARITAN = 172;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_UNIFIED_CANADIAN_ABORIGINAL_SYLLABICS_EXTENDED = 173;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_UNIFIED_CANADIAN_ABORIGINAL_SYLLABICS_EXTENDED = 173;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_TAI_THAM = 174;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_TAI_THAM = 174;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_VEDIC_EXTENSIONS = 175;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_VEDIC_EXTENSIONS = 175;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_LISU = 176;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_LISU = 176;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_BAMUM = 177;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_BAMUM = 177;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_COMMON_INDIC_NUMBER_FORMS = 178;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_COMMON_INDIC_NUMBER_FORMS = 178;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_DEVANAGARI_EXTENDED = 179;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_DEVANAGARI_EXTENDED = 179;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_HANGUL_JAMO_EXTENDED_A = 180;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_HANGUL_JAMO_EXTENDED_A = 180;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_JAVANESE = 181;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_JAVANESE = 181;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_MYANMAR_EXTENDED_A = 182;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_MYANMAR_EXTENDED_A = 182;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_TAI_VIET = 183;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_TAI_VIET = 183;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_MEETEI_MAYEK = 184;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_MEETEI_MAYEK = 184;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_HANGUL_JAMO_EXTENDED_B = 185;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_HANGUL_JAMO_EXTENDED_B = 185;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_IMPERIAL_ARAMAIC = 186;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_IMPERIAL_ARAMAIC = 186;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_OLD_SOUTH_ARABIAN = 187;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_OLD_SOUTH_ARABIAN = 187;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_AVESTAN = 188;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_AVESTAN = 188;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_INSCRIPTIONAL_PARTHIAN = 189;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_INSCRIPTIONAL_PARTHIAN = 189;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_INSCRIPTIONAL_PAHLAVI = 190;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_INSCRIPTIONAL_PAHLAVI = 190;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_OLD_TURKIC = 191;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_OLD_TURKIC = 191;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_RUMI_NUMERAL_SYMBOLS = 192;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_RUMI_NUMERAL_SYMBOLS = 192;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_KAITHI = 193;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_KAITHI = 193;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_EGYPTIAN_HIEROGLYPHS = 194;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_EGYPTIAN_HIEROGLYPHS = 194;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_ENCLOSED_ALPHANUMERIC_SUPPLEMENT = 195;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_ENCLOSED_ALPHANUMERIC_SUPPLEMENT = 195;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_ENCLOSED_IDEOGRAPHIC_SUPPLEMENT = 196;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_ENCLOSED_IDEOGRAPHIC_SUPPLEMENT = 196;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_CJK_UNIFIED_IDEOGRAPHS_EXTENSION_C = 197;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_CJK_UNIFIED_IDEOGRAPHS_EXTENSION_C = 197;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_MANDAIC = 198;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_MANDAIC = 198;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_BATAK = 199;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_BATAK = 199;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_ETHIOPIC_EXTENDED_A = 200;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_ETHIOPIC_EXTENDED_A = 200;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_BRAHMI = 201;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_BRAHMI = 201;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_BAMUM_SUPPLEMENT = 202;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_BAMUM_SUPPLEMENT = 202;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_KANA_SUPPLEMENT = 203;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_KANA_SUPPLEMENT = 203;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_PLAYING_CARDS = 204;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_PLAYING_CARDS = 204;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_MISCELLANEOUS_SYMBOLS_AND_PICTOGRAPHS = 205;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_MISCELLANEOUS_SYMBOLS_AND_PICTOGRAPHS = 205;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_EMOTICONS = 206;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_EMOTICONS = 206;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_TRANSPORT_AND_MAP_SYMBOLS = 207;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_TRANSPORT_AND_MAP_SYMBOLS = 207;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_ALCHEMICAL_SYMBOLS = 208;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_ALCHEMICAL_SYMBOLS = 208;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_CJK_UNIFIED_IDEOGRAPHS_EXTENSION_D = 209;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_CJK_UNIFIED_IDEOGRAPHS_EXTENSION_D = 209;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_ARABIC_EXTENDED_A = 210;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_ARABIC_EXTENDED_A = 210;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_ARABIC_MATHEMATICAL_ALPHABETIC_SYMBOLS = 211;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_ARABIC_MATHEMATICAL_ALPHABETIC_SYMBOLS = 211;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_CHAKMA = 212;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_CHAKMA = 212;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_MEETEI_MAYEK_EXTENSIONS = 213;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_MEETEI_MAYEK_EXTENSIONS = 213;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_MEROITIC_CURSIVE = 214;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_MEROITIC_CURSIVE = 214;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_MEROITIC_HIEROGLYPHS = 215;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_MEROITIC_HIEROGLYPHS = 215;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_MIAO = 216;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_MIAO = 216;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_SHARADA = 217;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_SHARADA = 217;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_SORA_SOMPENG = 218;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_SORA_SOMPENG = 218;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_SUNDANESE_SUPPLEMENT = 219;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_SUNDANESE_SUPPLEMENT = 219;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_TAKRI = 220;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_TAKRI = 220;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_BASSA_VAH = 221;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_BASSA_VAH = 221;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_CAUCASIAN_ALBANIAN = 222;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_CAUCASIAN_ALBANIAN = 222;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_COPTIC_EPACT_NUMBERS = 223;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_COPTIC_EPACT_NUMBERS = 223;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_COMBINING_DIACRITICAL_MARKS_EXTENDED = 224;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_COMBINING_DIACRITICAL_MARKS_EXTENDED = 224;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_DUPLOYAN = 225;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_DUPLOYAN = 225;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_ELBASAN = 226;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_ELBASAN = 226;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_GEOMETRIC_SHAPES_EXTENDED = 227;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_GEOMETRIC_SHAPES_EXTENDED = 227;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_GRANTHA = 228;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_GRANTHA = 228;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_KHOJKI = 229;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_KHOJKI = 229;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_KHUDAWADI = 230;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_KHUDAWADI = 230;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_LATIN_EXTENDED_E = 231;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_LATIN_EXTENDED_E = 231;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_LINEAR_A = 232;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_LINEAR_A = 232;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_MAHAJANI = 233;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_MAHAJANI = 233;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_MANICHAEAN = 234;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_MANICHAEAN = 234;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_MENDE_KIKAKUI = 235;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_MENDE_KIKAKUI = 235;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_MODI = 236;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_MODI = 236;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_MRO = 237;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_MRO = 237;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_MYANMAR_EXTENDED_B = 238;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_MYANMAR_EXTENDED_B = 238;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_NABATAEAN = 239;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_NABATAEAN = 239;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_OLD_NORTH_ARABIAN = 240;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_OLD_NORTH_ARABIAN = 240;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_OLD_PERMIC = 241;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_OLD_PERMIC = 241;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_ORNAMENTAL_DINGBATS = 242;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_ORNAMENTAL_DINGBATS = 242;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_PAHAWH_HMONG = 243;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_PAHAWH_HMONG = 243;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_PALMYRENE = 244;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_PALMYRENE = 244;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_PAU_CIN_HAU = 245;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_PAU_CIN_HAU = 245;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_PSALTER_PAHLAVI = 246;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_PSALTER_PAHLAVI = 246;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_SHORTHAND_FORMAT_CONTROLS = 247;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_SHORTHAND_FORMAT_CONTROLS = 247;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_SIDDHAM = 248;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_SIDDHAM = 248;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_SINHALA_ARCHAIC_NUMBERS = 249;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_SINHALA_ARCHAIC_NUMBERS = 249;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_SUPPLEMENTAL_ARROWS_C = 250;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_SUPPLEMENTAL_ARROWS_C = 250;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_TIRHUTA = 251;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_TIRHUTA = 251;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_WARANG_CITI = 252;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_WARANG_CITI = 252;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_COUNT = 309;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_COUNT = 309;

    #[Mago\AvailableUntil(80399)]
    public const BLOCK_CODE_INVALID_CODE = -1;

    #[Mago\AvailableSince(80400)]
    public const int BLOCK_CODE_INVALID_CODE = -1;

    #[Mago\AvailableUntil(80399)]
    public const BPT_NONE = 0;

    #[Mago\AvailableSince(80400)]
    public const int BPT_NONE = 0;

    #[Mago\AvailableUntil(80399)]
    public const BPT_OPEN = 1;

    #[Mago\AvailableSince(80400)]
    public const int BPT_OPEN = 1;

    #[Mago\AvailableUntil(80399)]
    public const BPT_CLOSE = 2;

    #[Mago\AvailableSince(80400)]
    public const int BPT_CLOSE = 2;

    #[Mago\AvailableUntil(80399)]
    public const BPT_COUNT = 3;

    #[Mago\AvailableSince(80400)]
    public const int BPT_COUNT = 3;

    #[Mago\AvailableUntil(80399)]
    public const EA_NEUTRAL = 0;

    #[Mago\AvailableSince(80400)]
    public const int EA_NEUTRAL = 0;

    #[Mago\AvailableUntil(80399)]
    public const EA_AMBIGUOUS = 1;

    #[Mago\AvailableSince(80400)]
    public const int EA_AMBIGUOUS = 1;

    #[Mago\AvailableUntil(80399)]
    public const EA_HALFWIDTH = 2;

    #[Mago\AvailableSince(80400)]
    public const int EA_HALFWIDTH = 2;

    #[Mago\AvailableUntil(80399)]
    public const EA_FULLWIDTH = 3;

    #[Mago\AvailableSince(80400)]
    public const int EA_FULLWIDTH = 3;

    #[Mago\AvailableUntil(80399)]
    public const EA_NARROW = 4;

    #[Mago\AvailableSince(80400)]
    public const int EA_NARROW = 4;

    #[Mago\AvailableUntil(80399)]
    public const EA_WIDE = 5;

    #[Mago\AvailableSince(80400)]
    public const int EA_WIDE = 5;

    #[Mago\AvailableUntil(80399)]
    public const EA_COUNT = 6;

    #[Mago\AvailableSince(80400)]
    public const int EA_COUNT = 6;

    #[Mago\AvailableUntil(80399)]
    public const UNICODE_CHAR_NAME = 0;

    #[Mago\AvailableSince(80400)]
    public const int UNICODE_CHAR_NAME = 0;

    #[Mago\AvailableUntil(80399)]
    public const UNICODE_10_CHAR_NAME = 1;

    #[Mago\AvailableSince(80400)]
    public const int UNICODE_10_CHAR_NAME = 1;

    #[Mago\AvailableUntil(80399)]
    public const EXTENDED_CHAR_NAME = 2;

    #[Mago\AvailableSince(80400)]
    public const int EXTENDED_CHAR_NAME = 2;

    #[Mago\AvailableUntil(80399)]
    public const CHAR_NAME_ALIAS = 3;

    #[Mago\AvailableSince(80400)]
    public const int CHAR_NAME_ALIAS = 3;

    #[Mago\AvailableUntil(80399)]
    public const CHAR_NAME_CHOICE_COUNT = 4;

    #[Mago\AvailableSince(80400)]
    public const int CHAR_NAME_CHOICE_COUNT = 4;

    #[Mago\AvailableUntil(80399)]
    public const SHORT_PROPERTY_NAME = 0;

    #[Mago\AvailableSince(80400)]
    public const int SHORT_PROPERTY_NAME = 0;

    #[Mago\AvailableUntil(80399)]
    public const LONG_PROPERTY_NAME = 1;

    #[Mago\AvailableSince(80400)]
    public const int LONG_PROPERTY_NAME = 1;

    #[Mago\AvailableUntil(80399)]
    public const PROPERTY_NAME_CHOICE_COUNT = 2;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_NAME_CHOICE_COUNT = 2;

    #[Mago\AvailableUntil(80399)]
    public const DT_NONE = 0;

    #[Mago\AvailableSince(80400)]
    public const int DT_NONE = 0;

    #[Mago\AvailableUntil(80399)]
    public const DT_CANONICAL = 1;

    #[Mago\AvailableSince(80400)]
    public const int DT_CANONICAL = 1;

    #[Mago\AvailableUntil(80399)]
    public const DT_COMPAT = 2;

    #[Mago\AvailableSince(80400)]
    public const int DT_COMPAT = 2;

    #[Mago\AvailableUntil(80399)]
    public const DT_CIRCLE = 3;

    #[Mago\AvailableSince(80400)]
    public const int DT_CIRCLE = 3;

    #[Mago\AvailableUntil(80399)]
    public const DT_FINAL = 4;

    #[Mago\AvailableSince(80400)]
    public const int DT_FINAL = 4;

    #[Mago\AvailableUntil(80399)]
    public const DT_FONT = 5;

    #[Mago\AvailableSince(80400)]
    public const int DT_FONT = 5;

    #[Mago\AvailableUntil(80399)]
    public const DT_FRACTION = 6;

    #[Mago\AvailableSince(80400)]
    public const int DT_FRACTION = 6;

    #[Mago\AvailableUntil(80399)]
    public const DT_INITIAL = 7;

    #[Mago\AvailableSince(80400)]
    public const int DT_INITIAL = 7;

    #[Mago\AvailableUntil(80399)]
    public const DT_ISOLATED = 8;

    #[Mago\AvailableSince(80400)]
    public const int DT_ISOLATED = 8;

    #[Mago\AvailableUntil(80399)]
    public const DT_MEDIAL = 9;

    #[Mago\AvailableSince(80400)]
    public const int DT_MEDIAL = 9;

    #[Mago\AvailableUntil(80399)]
    public const DT_NARROW = 10;

    #[Mago\AvailableSince(80400)]
    public const int DT_NARROW = 10;

    #[Mago\AvailableUntil(80399)]
    public const DT_NOBREAK = 11;

    #[Mago\AvailableSince(80400)]
    public const int DT_NOBREAK = 11;

    #[Mago\AvailableUntil(80399)]
    public const DT_SMALL = 12;

    #[Mago\AvailableSince(80400)]
    public const int DT_SMALL = 12;

    #[Mago\AvailableUntil(80399)]
    public const DT_SQUARE = 13;

    #[Mago\AvailableSince(80400)]
    public const int DT_SQUARE = 13;

    #[Mago\AvailableUntil(80399)]
    public const DT_SUB = 14;

    #[Mago\AvailableSince(80400)]
    public const int DT_SUB = 14;

    #[Mago\AvailableUntil(80399)]
    public const DT_SUPER = 15;

    #[Mago\AvailableSince(80400)]
    public const int DT_SUPER = 15;

    #[Mago\AvailableUntil(80399)]
    public const DT_VERTICAL = 16;

    #[Mago\AvailableSince(80400)]
    public const int DT_VERTICAL = 16;

    #[Mago\AvailableUntil(80399)]
    public const DT_WIDE = 17;

    #[Mago\AvailableSince(80400)]
    public const int DT_WIDE = 17;

    #[Mago\AvailableUntil(80399)]
    public const DT_COUNT = 18;

    #[Mago\AvailableSince(80400)]
    public const int DT_COUNT = 18;

    #[Mago\AvailableUntil(80399)]
    public const JT_NON_JOINING = 0;

    #[Mago\AvailableSince(80400)]
    public const int JT_NON_JOINING = 0;

    #[Mago\AvailableUntil(80399)]
    public const JT_JOIN_CAUSING = 1;

    #[Mago\AvailableSince(80400)]
    public const int JT_JOIN_CAUSING = 1;

    #[Mago\AvailableUntil(80399)]
    public const JT_DUAL_JOINING = 2;

    #[Mago\AvailableSince(80400)]
    public const int JT_DUAL_JOINING = 2;

    #[Mago\AvailableUntil(80399)]
    public const JT_LEFT_JOINING = 3;

    #[Mago\AvailableSince(80400)]
    public const int JT_LEFT_JOINING = 3;

    #[Mago\AvailableUntil(80399)]
    public const JT_RIGHT_JOINING = 4;

    #[Mago\AvailableSince(80400)]
    public const int JT_RIGHT_JOINING = 4;

    #[Mago\AvailableUntil(80399)]
    public const JT_TRANSPARENT = 5;

    #[Mago\AvailableSince(80400)]
    public const int JT_TRANSPARENT = 5;

    #[Mago\AvailableUntil(80399)]
    public const JT_COUNT = 6;

    #[Mago\AvailableSince(80400)]
    public const int JT_COUNT = 6;

    #[Mago\AvailableUntil(80399)]
    public const JG_NO_JOINING_GROUP = 0;

    #[Mago\AvailableSince(80400)]
    public const int JG_NO_JOINING_GROUP = 0;

    #[Mago\AvailableUntil(80399)]
    public const JG_AIN = 1;

    #[Mago\AvailableSince(80400)]
    public const int JG_AIN = 1;

    #[Mago\AvailableUntil(80399)]
    public const JG_ALAPH = 2;

    #[Mago\AvailableSince(80400)]
    public const int JG_ALAPH = 2;

    #[Mago\AvailableUntil(80399)]
    public const JG_ALEF = 3;

    #[Mago\AvailableSince(80400)]
    public const int JG_ALEF = 3;

    #[Mago\AvailableUntil(80399)]
    public const JG_BEH = 4;

    #[Mago\AvailableSince(80400)]
    public const int JG_BEH = 4;

    #[Mago\AvailableUntil(80399)]
    public const JG_BETH = 5;

    #[Mago\AvailableSince(80400)]
    public const int JG_BETH = 5;

    #[Mago\AvailableUntil(80399)]
    public const JG_DAL = 6;

    #[Mago\AvailableSince(80400)]
    public const int JG_DAL = 6;

    #[Mago\AvailableUntil(80399)]
    public const JG_DALATH_RISH = 7;

    #[Mago\AvailableSince(80400)]
    public const int JG_DALATH_RISH = 7;

    #[Mago\AvailableUntil(80399)]
    public const JG_E = 8;

    #[Mago\AvailableSince(80400)]
    public const int JG_E = 8;

    #[Mago\AvailableUntil(80399)]
    public const JG_FEH = 9;

    #[Mago\AvailableSince(80400)]
    public const int JG_FEH = 9;

    #[Mago\AvailableUntil(80399)]
    public const JG_FINAL_SEMKATH = 10;

    #[Mago\AvailableSince(80400)]
    public const int JG_FINAL_SEMKATH = 10;

    #[Mago\AvailableUntil(80399)]
    public const JG_GAF = 11;

    #[Mago\AvailableSince(80400)]
    public const int JG_GAF = 11;

    #[Mago\AvailableUntil(80399)]
    public const JG_GAMAL = 12;

    #[Mago\AvailableSince(80400)]
    public const int JG_GAMAL = 12;

    #[Mago\AvailableUntil(80399)]
    public const JG_HAH = 13;

    #[Mago\AvailableSince(80400)]
    public const int JG_HAH = 13;

    #[Mago\AvailableUntil(80399)]
    public const JG_TEH_MARBUTA_GOAL = 14;

    #[Mago\AvailableSince(80400)]
    public const int JG_TEH_MARBUTA_GOAL = 14;

    #[Mago\AvailableUntil(80399)]
    public const JG_HAMZA_ON_HEH_GOAL = 14;

    #[Mago\AvailableSince(80400)]
    public const int JG_HAMZA_ON_HEH_GOAL = 14;

    #[Mago\AvailableUntil(80399)]
    public const JG_HE = 15;

    #[Mago\AvailableSince(80400)]
    public const int JG_HE = 15;

    #[Mago\AvailableUntil(80399)]
    public const JG_HEH = 16;

    #[Mago\AvailableSince(80400)]
    public const int JG_HEH = 16;

    #[Mago\AvailableUntil(80399)]
    public const JG_HEH_GOAL = 17;

    #[Mago\AvailableSince(80400)]
    public const int JG_HEH_GOAL = 17;

    #[Mago\AvailableUntil(80399)]
    public const JG_HETH = 18;

    #[Mago\AvailableSince(80400)]
    public const int JG_HETH = 18;

    #[Mago\AvailableUntil(80399)]
    public const JG_KAF = 19;

    #[Mago\AvailableSince(80400)]
    public const int JG_KAF = 19;

    #[Mago\AvailableUntil(80399)]
    public const JG_KAPH = 20;

    #[Mago\AvailableSince(80400)]
    public const int JG_KAPH = 20;

    #[Mago\AvailableUntil(80399)]
    public const JG_KNOTTED_HEH = 21;

    #[Mago\AvailableSince(80400)]
    public const int JG_KNOTTED_HEH = 21;

    #[Mago\AvailableUntil(80399)]
    public const JG_LAM = 22;

    #[Mago\AvailableSince(80400)]
    public const int JG_LAM = 22;

    #[Mago\AvailableUntil(80399)]
    public const JG_LAMADH = 23;

    #[Mago\AvailableSince(80400)]
    public const int JG_LAMADH = 23;

    #[Mago\AvailableUntil(80399)]
    public const JG_MEEM = 24;

    #[Mago\AvailableSince(80400)]
    public const int JG_MEEM = 24;

    #[Mago\AvailableUntil(80399)]
    public const JG_MIM = 25;

    #[Mago\AvailableSince(80400)]
    public const int JG_MIM = 25;

    #[Mago\AvailableUntil(80399)]
    public const JG_NOON = 26;

    #[Mago\AvailableSince(80400)]
    public const int JG_NOON = 26;

    #[Mago\AvailableUntil(80399)]
    public const JG_NUN = 27;

    #[Mago\AvailableSince(80400)]
    public const int JG_NUN = 27;

    #[Mago\AvailableUntil(80399)]
    public const JG_PE = 28;

    #[Mago\AvailableSince(80400)]
    public const int JG_PE = 28;

    #[Mago\AvailableUntil(80399)]
    public const JG_QAF = 29;

    #[Mago\AvailableSince(80400)]
    public const int JG_QAF = 29;

    #[Mago\AvailableUntil(80399)]
    public const JG_QAPH = 30;

    #[Mago\AvailableSince(80400)]
    public const int JG_QAPH = 30;

    #[Mago\AvailableUntil(80399)]
    public const JG_REH = 31;

    #[Mago\AvailableSince(80400)]
    public const int JG_REH = 31;

    #[Mago\AvailableUntil(80399)]
    public const JG_REVERSED_PE = 32;

    #[Mago\AvailableSince(80400)]
    public const int JG_REVERSED_PE = 32;

    #[Mago\AvailableUntil(80399)]
    public const JG_SAD = 33;

    #[Mago\AvailableSince(80400)]
    public const int JG_SAD = 33;

    #[Mago\AvailableUntil(80399)]
    public const JG_SADHE = 34;

    #[Mago\AvailableSince(80400)]
    public const int JG_SADHE = 34;

    #[Mago\AvailableUntil(80399)]
    public const JG_SEEN = 35;

    #[Mago\AvailableSince(80400)]
    public const int JG_SEEN = 35;

    #[Mago\AvailableUntil(80399)]
    public const JG_SEMKATH = 36;

    #[Mago\AvailableSince(80400)]
    public const int JG_SEMKATH = 36;

    #[Mago\AvailableUntil(80399)]
    public const JG_SHIN = 37;

    #[Mago\AvailableSince(80400)]
    public const int JG_SHIN = 37;

    #[Mago\AvailableUntil(80399)]
    public const JG_SWASH_KAF = 38;

    #[Mago\AvailableSince(80400)]
    public const int JG_SWASH_KAF = 38;

    #[Mago\AvailableUntil(80399)]
    public const JG_SYRIAC_WAW = 39;

    #[Mago\AvailableSince(80400)]
    public const int JG_SYRIAC_WAW = 39;

    #[Mago\AvailableUntil(80399)]
    public const JG_TAH = 40;

    #[Mago\AvailableSince(80400)]
    public const int JG_TAH = 40;

    #[Mago\AvailableUntil(80399)]
    public const JG_TAW = 41;

    #[Mago\AvailableSince(80400)]
    public const int JG_TAW = 41;

    #[Mago\AvailableUntil(80399)]
    public const JG_TEH_MARBUTA = 42;

    #[Mago\AvailableSince(80400)]
    public const int JG_TEH_MARBUTA = 42;

    #[Mago\AvailableUntil(80399)]
    public const JG_TETH = 43;

    #[Mago\AvailableSince(80400)]
    public const int JG_TETH = 43;

    #[Mago\AvailableUntil(80399)]
    public const JG_WAW = 44;

    #[Mago\AvailableSince(80400)]
    public const int JG_WAW = 44;

    #[Mago\AvailableUntil(80399)]
    public const JG_YEH = 45;

    #[Mago\AvailableSince(80400)]
    public const int JG_YEH = 45;

    #[Mago\AvailableUntil(80399)]
    public const JG_YEH_BARREE = 46;

    #[Mago\AvailableSince(80400)]
    public const int JG_YEH_BARREE = 46;

    #[Mago\AvailableUntil(80399)]
    public const JG_YEH_WITH_TAIL = 47;

    #[Mago\AvailableSince(80400)]
    public const int JG_YEH_WITH_TAIL = 47;

    #[Mago\AvailableUntil(80399)]
    public const JG_YUDH = 48;

    #[Mago\AvailableSince(80400)]
    public const int JG_YUDH = 48;

    #[Mago\AvailableUntil(80399)]
    public const JG_YUDH_HE = 49;

    #[Mago\AvailableSince(80400)]
    public const int JG_YUDH_HE = 49;

    #[Mago\AvailableUntil(80399)]
    public const JG_ZAIN = 50;

    #[Mago\AvailableSince(80400)]
    public const int JG_ZAIN = 50;

    #[Mago\AvailableUntil(80399)]
    public const JG_FE = 51;

    #[Mago\AvailableSince(80400)]
    public const int JG_FE = 51;

    #[Mago\AvailableUntil(80399)]
    public const JG_KHAPH = 52;

    #[Mago\AvailableSince(80400)]
    public const int JG_KHAPH = 52;

    #[Mago\AvailableUntil(80399)]
    public const JG_ZHAIN = 53;

    #[Mago\AvailableSince(80400)]
    public const int JG_ZHAIN = 53;

    #[Mago\AvailableUntil(80399)]
    public const JG_BURUSHASKI_YEH_BARREE = 54;

    #[Mago\AvailableSince(80400)]
    public const int JG_BURUSHASKI_YEH_BARREE = 54;

    #[Mago\AvailableUntil(80399)]
    public const JG_FARSI_YEH = 55;

    #[Mago\AvailableSince(80400)]
    public const int JG_FARSI_YEH = 55;

    #[Mago\AvailableUntil(80399)]
    public const JG_NYA = 56;

    #[Mago\AvailableSince(80400)]
    public const int JG_NYA = 56;

    #[Mago\AvailableUntil(80399)]
    public const JG_ROHINGYA_YEH = 57;

    #[Mago\AvailableSince(80400)]
    public const int JG_ROHINGYA_YEH = 57;

    #[Mago\AvailableUntil(80399)]
    public const JG_MANICHAEAN_ALEPH = 58;

    #[Mago\AvailableSince(80400)]
    public const int JG_MANICHAEAN_ALEPH = 58;

    #[Mago\AvailableUntil(80399)]
    public const JG_MANICHAEAN_AYIN = 59;

    #[Mago\AvailableSince(80400)]
    public const int JG_MANICHAEAN_AYIN = 59;

    #[Mago\AvailableUntil(80399)]
    public const JG_MANICHAEAN_BETH = 60;

    #[Mago\AvailableSince(80400)]
    public const int JG_MANICHAEAN_BETH = 60;

    #[Mago\AvailableUntil(80399)]
    public const JG_MANICHAEAN_DALETH = 61;

    #[Mago\AvailableSince(80400)]
    public const int JG_MANICHAEAN_DALETH = 61;

    #[Mago\AvailableUntil(80399)]
    public const JG_MANICHAEAN_DHAMEDH = 62;

    #[Mago\AvailableSince(80400)]
    public const int JG_MANICHAEAN_DHAMEDH = 62;

    #[Mago\AvailableUntil(80399)]
    public const JG_MANICHAEAN_FIVE = 63;

    #[Mago\AvailableSince(80400)]
    public const int JG_MANICHAEAN_FIVE = 63;

    #[Mago\AvailableUntil(80399)]
    public const JG_MANICHAEAN_GIMEL = 64;

    #[Mago\AvailableSince(80400)]
    public const int JG_MANICHAEAN_GIMEL = 64;

    #[Mago\AvailableUntil(80399)]
    public const JG_MANICHAEAN_HETH = 65;

    #[Mago\AvailableSince(80400)]
    public const int JG_MANICHAEAN_HETH = 65;

    #[Mago\AvailableUntil(80399)]
    public const JG_MANICHAEAN_HUNDRED = 66;

    #[Mago\AvailableSince(80400)]
    public const int JG_MANICHAEAN_HUNDRED = 66;

    #[Mago\AvailableUntil(80399)]
    public const JG_MANICHAEAN_KAPH = 67;

    #[Mago\AvailableSince(80400)]
    public const int JG_MANICHAEAN_KAPH = 67;

    #[Mago\AvailableUntil(80399)]
    public const JG_MANICHAEAN_LAMEDH = 68;

    #[Mago\AvailableSince(80400)]
    public const int JG_MANICHAEAN_LAMEDH = 68;

    #[Mago\AvailableUntil(80399)]
    public const JG_MANICHAEAN_MEM = 69;

    #[Mago\AvailableSince(80400)]
    public const int JG_MANICHAEAN_MEM = 69;

    #[Mago\AvailableUntil(80399)]
    public const JG_MANICHAEAN_NUN = 70;

    #[Mago\AvailableSince(80400)]
    public const int JG_MANICHAEAN_NUN = 70;

    #[Mago\AvailableUntil(80399)]
    public const JG_MANICHAEAN_ONE = 71;

    #[Mago\AvailableSince(80400)]
    public const int JG_MANICHAEAN_ONE = 71;

    #[Mago\AvailableUntil(80399)]
    public const JG_MANICHAEAN_PE = 72;

    #[Mago\AvailableSince(80400)]
    public const int JG_MANICHAEAN_PE = 72;

    #[Mago\AvailableUntil(80399)]
    public const JG_MANICHAEAN_QOPH = 73;

    #[Mago\AvailableSince(80400)]
    public const int JG_MANICHAEAN_QOPH = 73;

    #[Mago\AvailableUntil(80399)]
    public const JG_MANICHAEAN_RESH = 74;

    #[Mago\AvailableSince(80400)]
    public const int JG_MANICHAEAN_RESH = 74;

    #[Mago\AvailableUntil(80399)]
    public const JG_MANICHAEAN_SADHE = 75;

    #[Mago\AvailableSince(80400)]
    public const int JG_MANICHAEAN_SADHE = 75;

    #[Mago\AvailableUntil(80399)]
    public const JG_MANICHAEAN_SAMEKH = 76;

    #[Mago\AvailableSince(80400)]
    public const int JG_MANICHAEAN_SAMEKH = 76;

    #[Mago\AvailableUntil(80399)]
    public const JG_MANICHAEAN_TAW = 77;

    #[Mago\AvailableSince(80400)]
    public const int JG_MANICHAEAN_TAW = 77;

    #[Mago\AvailableUntil(80399)]
    public const JG_MANICHAEAN_TEN = 78;

    #[Mago\AvailableSince(80400)]
    public const int JG_MANICHAEAN_TEN = 78;

    #[Mago\AvailableUntil(80399)]
    public const JG_MANICHAEAN_TETH = 79;

    #[Mago\AvailableSince(80400)]
    public const int JG_MANICHAEAN_TETH = 79;

    #[Mago\AvailableUntil(80399)]
    public const JG_MANICHAEAN_THAMEDH = 80;

    #[Mago\AvailableSince(80400)]
    public const int JG_MANICHAEAN_THAMEDH = 80;

    #[Mago\AvailableUntil(80399)]
    public const JG_MANICHAEAN_TWENTY = 81;

    #[Mago\AvailableSince(80400)]
    public const int JG_MANICHAEAN_TWENTY = 81;

    #[Mago\AvailableUntil(80399)]
    public const JG_MANICHAEAN_WAW = 82;

    #[Mago\AvailableSince(80400)]
    public const int JG_MANICHAEAN_WAW = 82;

    #[Mago\AvailableUntil(80399)]
    public const JG_MANICHAEAN_YODH = 83;

    #[Mago\AvailableSince(80400)]
    public const int JG_MANICHAEAN_YODH = 83;

    #[Mago\AvailableUntil(80399)]
    public const JG_MANICHAEAN_ZAYIN = 84;

    #[Mago\AvailableSince(80400)]
    public const int JG_MANICHAEAN_ZAYIN = 84;

    #[Mago\AvailableUntil(80399)]
    public const JG_STRAIGHT_WAW = 85;

    #[Mago\AvailableSince(80400)]
    public const int JG_STRAIGHT_WAW = 85;

    #[Mago\AvailableUntil(80399)]
    public const JG_COUNT = 102;

    #[Mago\AvailableSince(80400)]
    public const int JG_COUNT = 102;

    #[Mago\AvailableUntil(80399)]
    public const GCB_OTHER = 0;

    #[Mago\AvailableSince(80400)]
    public const int GCB_OTHER = 0;

    #[Mago\AvailableUntil(80399)]
    public const GCB_CONTROL = 1;

    #[Mago\AvailableSince(80400)]
    public const int GCB_CONTROL = 1;

    #[Mago\AvailableUntil(80399)]
    public const GCB_CR = 2;

    #[Mago\AvailableSince(80400)]
    public const int GCB_CR = 2;

    #[Mago\AvailableUntil(80399)]
    public const GCB_EXTEND = 3;

    #[Mago\AvailableSince(80400)]
    public const int GCB_EXTEND = 3;

    #[Mago\AvailableUntil(80399)]
    public const GCB_L = 4;

    #[Mago\AvailableSince(80400)]
    public const int GCB_L = 4;

    #[Mago\AvailableUntil(80399)]
    public const GCB_LF = 5;

    #[Mago\AvailableSince(80400)]
    public const int GCB_LF = 5;

    #[Mago\AvailableUntil(80399)]
    public const GCB_LV = 6;

    #[Mago\AvailableSince(80400)]
    public const int GCB_LV = 6;

    #[Mago\AvailableUntil(80399)]
    public const GCB_LVT = 7;

    #[Mago\AvailableSince(80400)]
    public const int GCB_LVT = 7;

    #[Mago\AvailableUntil(80399)]
    public const GCB_T = 8;

    #[Mago\AvailableSince(80400)]
    public const int GCB_T = 8;

    #[Mago\AvailableUntil(80399)]
    public const GCB_V = 9;

    #[Mago\AvailableSince(80400)]
    public const int GCB_V = 9;

    #[Mago\AvailableUntil(80399)]
    public const GCB_SPACING_MARK = 10;

    #[Mago\AvailableSince(80400)]
    public const int GCB_SPACING_MARK = 10;

    #[Mago\AvailableUntil(80399)]
    public const GCB_PREPEND = 11;

    #[Mago\AvailableSince(80400)]
    public const int GCB_PREPEND = 11;

    #[Mago\AvailableUntil(80399)]
    public const GCB_REGIONAL_INDICATOR = 12;

    #[Mago\AvailableSince(80400)]
    public const int GCB_REGIONAL_INDICATOR = 12;

    #[Mago\AvailableUntil(80399)]
    public const GCB_COUNT = 18;

    #[Mago\AvailableSince(80400)]
    public const int GCB_COUNT = 18;

    #[Mago\AvailableUntil(80399)]
    public const WB_OTHER = 0;

    #[Mago\AvailableSince(80400)]
    public const int WB_OTHER = 0;

    #[Mago\AvailableUntil(80399)]
    public const WB_ALETTER = 1;

    #[Mago\AvailableSince(80400)]
    public const int WB_ALETTER = 1;

    #[Mago\AvailableUntil(80399)]
    public const WB_FORMAT = 2;

    #[Mago\AvailableSince(80400)]
    public const int WB_FORMAT = 2;

    #[Mago\AvailableUntil(80399)]
    public const WB_KATAKANA = 3;

    #[Mago\AvailableSince(80400)]
    public const int WB_KATAKANA = 3;

    #[Mago\AvailableUntil(80399)]
    public const WB_MIDLETTER = 4;

    #[Mago\AvailableSince(80400)]
    public const int WB_MIDLETTER = 4;

    #[Mago\AvailableUntil(80399)]
    public const WB_MIDNUM = 5;

    #[Mago\AvailableSince(80400)]
    public const int WB_MIDNUM = 5;

    #[Mago\AvailableUntil(80399)]
    public const WB_NUMERIC = 6;

    #[Mago\AvailableSince(80400)]
    public const int WB_NUMERIC = 6;

    #[Mago\AvailableUntil(80399)]
    public const WB_EXTENDNUMLET = 7;

    #[Mago\AvailableSince(80400)]
    public const int WB_EXTENDNUMLET = 7;

    #[Mago\AvailableUntil(80399)]
    public const WB_CR = 8;

    #[Mago\AvailableSince(80400)]
    public const int WB_CR = 8;

    #[Mago\AvailableUntil(80399)]
    public const WB_EXTEND = 9;

    #[Mago\AvailableSince(80400)]
    public const int WB_EXTEND = 9;

    #[Mago\AvailableUntil(80399)]
    public const WB_LF = 10;

    #[Mago\AvailableSince(80400)]
    public const int WB_LF = 10;

    #[Mago\AvailableUntil(80399)]
    public const WB_MIDNUMLET = 11;

    #[Mago\AvailableSince(80400)]
    public const int WB_MIDNUMLET = 11;

    #[Mago\AvailableUntil(80399)]
    public const WB_NEWLINE = 12;

    #[Mago\AvailableSince(80400)]
    public const int WB_NEWLINE = 12;

    #[Mago\AvailableUntil(80399)]
    public const WB_REGIONAL_INDICATOR = 13;

    #[Mago\AvailableSince(80400)]
    public const int WB_REGIONAL_INDICATOR = 13;

    #[Mago\AvailableUntil(80399)]
    public const WB_HEBREW_LETTER = 14;

    #[Mago\AvailableSince(80400)]
    public const int WB_HEBREW_LETTER = 14;

    #[Mago\AvailableUntil(80399)]
    public const WB_SINGLE_QUOTE = 15;

    #[Mago\AvailableSince(80400)]
    public const int WB_SINGLE_QUOTE = 15;

    #[Mago\AvailableUntil(80399)]
    public const WB_DOUBLE_QUOTE = 16;

    #[Mago\AvailableSince(80400)]
    public const int WB_DOUBLE_QUOTE = 16;

    #[Mago\AvailableUntil(80399)]
    public const WB_COUNT = 23;

    #[Mago\AvailableSince(80400)]
    public const int WB_COUNT = 23;

    #[Mago\AvailableUntil(80399)]
    public const SB_OTHER = 0;

    #[Mago\AvailableSince(80400)]
    public const int SB_OTHER = 0;

    #[Mago\AvailableUntil(80399)]
    public const SB_ATERM = 1;

    #[Mago\AvailableSince(80400)]
    public const int SB_ATERM = 1;

    #[Mago\AvailableUntil(80399)]
    public const SB_CLOSE = 2;

    #[Mago\AvailableSince(80400)]
    public const int SB_CLOSE = 2;

    #[Mago\AvailableUntil(80399)]
    public const SB_FORMAT = 3;

    #[Mago\AvailableSince(80400)]
    public const int SB_FORMAT = 3;

    #[Mago\AvailableUntil(80399)]
    public const SB_LOWER = 4;

    #[Mago\AvailableSince(80400)]
    public const int SB_LOWER = 4;

    #[Mago\AvailableUntil(80399)]
    public const SB_NUMERIC = 5;

    #[Mago\AvailableSince(80400)]
    public const int SB_NUMERIC = 5;

    #[Mago\AvailableUntil(80399)]
    public const SB_OLETTER = 6;

    #[Mago\AvailableSince(80400)]
    public const int SB_OLETTER = 6;

    #[Mago\AvailableUntil(80399)]
    public const SB_SEP = 7;

    #[Mago\AvailableSince(80400)]
    public const int SB_SEP = 7;

    #[Mago\AvailableUntil(80399)]
    public const SB_SP = 8;

    #[Mago\AvailableSince(80400)]
    public const int SB_SP = 8;

    #[Mago\AvailableUntil(80399)]
    public const SB_STERM = 9;

    #[Mago\AvailableSince(80400)]
    public const int SB_STERM = 9;

    #[Mago\AvailableUntil(80399)]
    public const SB_UPPER = 10;

    #[Mago\AvailableSince(80400)]
    public const int SB_UPPER = 10;

    #[Mago\AvailableUntil(80399)]
    public const SB_CR = 11;

    #[Mago\AvailableSince(80400)]
    public const int SB_CR = 11;

    #[Mago\AvailableUntil(80399)]
    public const SB_EXTEND = 12;

    #[Mago\AvailableSince(80400)]
    public const int SB_EXTEND = 12;

    #[Mago\AvailableUntil(80399)]
    public const SB_LF = 13;

    #[Mago\AvailableSince(80400)]
    public const int SB_LF = 13;

    #[Mago\AvailableUntil(80399)]
    public const SB_SCONTINUE = 14;

    #[Mago\AvailableSince(80400)]
    public const int SB_SCONTINUE = 14;

    #[Mago\AvailableUntil(80399)]
    public const SB_COUNT = 15;

    #[Mago\AvailableSince(80400)]
    public const int SB_COUNT = 15;

    #[Mago\AvailableUntil(80399)]
    public const LB_UNKNOWN = 0;

    #[Mago\AvailableSince(80400)]
    public const int LB_UNKNOWN = 0;

    #[Mago\AvailableUntil(80399)]
    public const LB_AMBIGUOUS = 1;

    #[Mago\AvailableSince(80400)]
    public const int LB_AMBIGUOUS = 1;

    #[Mago\AvailableUntil(80399)]
    public const LB_ALPHABETIC = 2;

    #[Mago\AvailableSince(80400)]
    public const int LB_ALPHABETIC = 2;

    #[Mago\AvailableUntil(80399)]
    public const LB_BREAK_BOTH = 3;

    #[Mago\AvailableSince(80400)]
    public const int LB_BREAK_BOTH = 3;

    #[Mago\AvailableUntil(80399)]
    public const LB_BREAK_AFTER = 4;

    #[Mago\AvailableSince(80400)]
    public const int LB_BREAK_AFTER = 4;

    #[Mago\AvailableUntil(80399)]
    public const LB_BREAK_BEFORE = 5;

    #[Mago\AvailableSince(80400)]
    public const int LB_BREAK_BEFORE = 5;

    #[Mago\AvailableUntil(80399)]
    public const LB_MANDATORY_BREAK = 6;

    #[Mago\AvailableSince(80400)]
    public const int LB_MANDATORY_BREAK = 6;

    #[Mago\AvailableUntil(80399)]
    public const LB_CONTINGENT_BREAK = 7;

    #[Mago\AvailableSince(80400)]
    public const int LB_CONTINGENT_BREAK = 7;

    #[Mago\AvailableUntil(80399)]
    public const LB_CLOSE_PUNCTUATION = 8;

    #[Mago\AvailableSince(80400)]
    public const int LB_CLOSE_PUNCTUATION = 8;

    #[Mago\AvailableUntil(80399)]
    public const LB_COMBINING_MARK = 9;

    #[Mago\AvailableSince(80400)]
    public const int LB_COMBINING_MARK = 9;

    #[Mago\AvailableUntil(80399)]
    public const LB_CARRIAGE_RETURN = 10;

    #[Mago\AvailableSince(80400)]
    public const int LB_CARRIAGE_RETURN = 10;

    #[Mago\AvailableUntil(80399)]
    public const LB_EXCLAMATION = 11;

    #[Mago\AvailableSince(80400)]
    public const int LB_EXCLAMATION = 11;

    #[Mago\AvailableUntil(80399)]
    public const LB_GLUE = 12;

    #[Mago\AvailableSince(80400)]
    public const int LB_GLUE = 12;

    #[Mago\AvailableUntil(80399)]
    public const LB_HYPHEN = 13;

    #[Mago\AvailableSince(80400)]
    public const int LB_HYPHEN = 13;

    #[Mago\AvailableUntil(80399)]
    public const LB_IDEOGRAPHIC = 14;

    #[Mago\AvailableSince(80400)]
    public const int LB_IDEOGRAPHIC = 14;

    #[Mago\AvailableUntil(80399)]
    public const LB_INSEPARABLE = 15;

    #[Mago\AvailableSince(80400)]
    public const int LB_INSEPARABLE = 15;

    #[Mago\AvailableUntil(80399)]
    public const LB_INSEPERABLE = 15;

    #[Mago\AvailableSince(80400)]
    public const int LB_INSEPERABLE = 15;

    #[Mago\AvailableUntil(80399)]
    public const LB_INFIX_NUMERIC = 16;

    #[Mago\AvailableSince(80400)]
    public const int LB_INFIX_NUMERIC = 16;

    #[Mago\AvailableUntil(80399)]
    public const LB_LINE_FEED = 17;

    #[Mago\AvailableSince(80400)]
    public const int LB_LINE_FEED = 17;

    #[Mago\AvailableUntil(80399)]
    public const LB_NONSTARTER = 18;

    #[Mago\AvailableSince(80400)]
    public const int LB_NONSTARTER = 18;

    #[Mago\AvailableUntil(80399)]
    public const LB_NUMERIC = 19;

    #[Mago\AvailableSince(80400)]
    public const int LB_NUMERIC = 19;

    #[Mago\AvailableUntil(80399)]
    public const LB_OPEN_PUNCTUATION = 20;

    #[Mago\AvailableSince(80400)]
    public const int LB_OPEN_PUNCTUATION = 20;

    #[Mago\AvailableUntil(80399)]
    public const LB_POSTFIX_NUMERIC = 21;

    #[Mago\AvailableSince(80400)]
    public const int LB_POSTFIX_NUMERIC = 21;

    #[Mago\AvailableUntil(80399)]
    public const LB_PREFIX_NUMERIC = 22;

    #[Mago\AvailableSince(80400)]
    public const int LB_PREFIX_NUMERIC = 22;

    #[Mago\AvailableUntil(80399)]
    public const LB_QUOTATION = 23;

    #[Mago\AvailableSince(80400)]
    public const int LB_QUOTATION = 23;

    #[Mago\AvailableUntil(80399)]
    public const LB_COMPLEX_CONTEXT = 24;

    #[Mago\AvailableSince(80400)]
    public const int LB_COMPLEX_CONTEXT = 24;

    #[Mago\AvailableUntil(80399)]
    public const LB_SURROGATE = 25;

    #[Mago\AvailableSince(80400)]
    public const int LB_SURROGATE = 25;

    #[Mago\AvailableUntil(80399)]
    public const LB_SPACE = 26;

    #[Mago\AvailableSince(80400)]
    public const int LB_SPACE = 26;

    #[Mago\AvailableUntil(80399)]
    public const LB_BREAK_SYMBOLS = 27;

    #[Mago\AvailableSince(80400)]
    public const int LB_BREAK_SYMBOLS = 27;

    #[Mago\AvailableUntil(80399)]
    public const LB_ZWSPACE = 28;

    #[Mago\AvailableSince(80400)]
    public const int LB_ZWSPACE = 28;

    #[Mago\AvailableUntil(80399)]
    public const LB_NEXT_LINE = 29;

    #[Mago\AvailableSince(80400)]
    public const int LB_NEXT_LINE = 29;

    #[Mago\AvailableUntil(80399)]
    public const LB_WORD_JOINER = 30;

    #[Mago\AvailableSince(80400)]
    public const int LB_WORD_JOINER = 30;

    #[Mago\AvailableUntil(80399)]
    public const LB_H2 = 31;

    #[Mago\AvailableSince(80400)]
    public const int LB_H2 = 31;

    #[Mago\AvailableUntil(80399)]
    public const LB_H3 = 32;

    #[Mago\AvailableSince(80400)]
    public const int LB_H3 = 32;

    #[Mago\AvailableUntil(80399)]
    public const LB_JL = 33;

    #[Mago\AvailableSince(80400)]
    public const int LB_JL = 33;

    #[Mago\AvailableUntil(80399)]
    public const LB_JT = 34;

    #[Mago\AvailableSince(80400)]
    public const int LB_JT = 34;

    #[Mago\AvailableUntil(80399)]
    public const LB_JV = 35;

    #[Mago\AvailableSince(80400)]
    public const int LB_JV = 35;

    #[Mago\AvailableUntil(80399)]
    public const LB_CLOSE_PARENTHESIS = 36;

    #[Mago\AvailableSince(80400)]
    public const int LB_CLOSE_PARENTHESIS = 36;

    #[Mago\AvailableUntil(80399)]
    public const LB_CONDITIONAL_JAPANESE_STARTER = 37;

    #[Mago\AvailableSince(80400)]
    public const int LB_CONDITIONAL_JAPANESE_STARTER = 37;

    #[Mago\AvailableUntil(80399)]
    public const LB_HEBREW_LETTER = 38;

    #[Mago\AvailableSince(80400)]
    public const int LB_HEBREW_LETTER = 38;

    #[Mago\AvailableUntil(80399)]
    public const LB_REGIONAL_INDICATOR = 39;

    #[Mago\AvailableSince(80400)]
    public const int LB_REGIONAL_INDICATOR = 39;

    #[Mago\AvailableUntil(80399)]
    public const LB_COUNT = 43;

    #[Mago\AvailableSince(80400)]
    public const int LB_COUNT = 43;

    #[Mago\AvailableUntil(80399)]
    public const NT_NONE = 0;

    #[Mago\AvailableSince(80400)]
    public const int NT_NONE = 0;

    #[Mago\AvailableUntil(80399)]
    public const NT_DECIMAL = 1;

    #[Mago\AvailableSince(80400)]
    public const int NT_DECIMAL = 1;

    #[Mago\AvailableUntil(80399)]
    public const NT_DIGIT = 2;

    #[Mago\AvailableSince(80400)]
    public const int NT_DIGIT = 2;

    #[Mago\AvailableUntil(80399)]
    public const NT_NUMERIC = 3;

    #[Mago\AvailableSince(80400)]
    public const int NT_NUMERIC = 3;

    #[Mago\AvailableUntil(80399)]
    public const NT_COUNT = 4;

    #[Mago\AvailableSince(80400)]
    public const int NT_COUNT = 4;

    #[Mago\AvailableUntil(80399)]
    public const HST_NOT_APPLICABLE = 0;

    #[Mago\AvailableSince(80400)]
    public const int HST_NOT_APPLICABLE = 0;

    #[Mago\AvailableUntil(80399)]
    public const HST_LEADING_JAMO = 1;

    #[Mago\AvailableSince(80400)]
    public const int HST_LEADING_JAMO = 1;

    #[Mago\AvailableUntil(80399)]
    public const HST_VOWEL_JAMO = 2;

    #[Mago\AvailableSince(80400)]
    public const int HST_VOWEL_JAMO = 2;

    #[Mago\AvailableUntil(80399)]
    public const HST_TRAILING_JAMO = 3;

    #[Mago\AvailableSince(80400)]
    public const int HST_TRAILING_JAMO = 3;

    #[Mago\AvailableUntil(80399)]
    public const HST_LV_SYLLABLE = 4;

    #[Mago\AvailableSince(80400)]
    public const int HST_LV_SYLLABLE = 4;

    #[Mago\AvailableUntil(80399)]
    public const HST_LVT_SYLLABLE = 5;

    #[Mago\AvailableSince(80400)]
    public const int HST_LVT_SYLLABLE = 5;

    #[Mago\AvailableUntil(80399)]
    public const HST_COUNT = 6;

    #[Mago\AvailableSince(80400)]
    public const int HST_COUNT = 6;

    #[Mago\AvailableUntil(80399)]
    public const NO_NUMERIC_VALUE = -123456789.0;

    #[Mago\AvailableSince(80400)]
    public const float NO_NUMERIC_VALUE = -123456789.0;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_IDS_UNARY_OPERATOR = 72;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_ID_COMPAT_MATH_START = 73;

    #[Mago\AvailableSince(80400)]
    public const int PROPERTY_ID_COMPAT_MATH_CONTINUE = 74;

    /**
     * @pure
     * @tentative-return-type
     */
    public static function hasBinaryProperty(int|string $codepoint, int $property): ?bool {}

    /** @tentative-return-type */
    public static function charAge(int|string $codepoint): ?array {}

    /** @tentative-return-type */
    public static function charDigitValue(int|string $codepoint): ?int {}

    /** @tentative-return-type */
    public static function charDirection(int|string $codepoint): ?int {}

    /** @tentative-return-type */
    public static function charFromName(string $name, int $type = IntlChar::UNICODE_CHAR_NAME): ?int {}

    /** @tentative-return-type */
    public static function charMirror(int|string $codepoint): string|int|null {}

    /** @tentative-return-type */
    public static function charName(int|string $codepoint, int $type = IntlChar::UNICODE_CHAR_NAME): ?string {}

    /** @tentative-return-type */
    public static function charType(int|string $codepoint): ?int {}

    /** @tentative-return-type */
    public static function chr(int|string $codepoint): ?string {}

    /** @tentative-return-type */
    public static function digit(int|string $codepoint, int $base = 10): int|false|null {}

    /** @tentative-return-type */
    #[Mago\AvailableUntil(80299)]
    public static function enumCharNames(
        int|string $start,
        int|string $end,
        callable $callback,
        int $type = IntlChar::UNICODE_CHAR_NAME,
    ): ?bool {}

    /**
     * @tentative-return-type
     * @return ?bool
     */
    #[Mago\AvailableSince(80300)]
    public static function enumCharNames(
        int|string $start,
        int|string $end,
        callable $callback,
        int $type = IntlChar::UNICODE_CHAR_NAME,
    ): bool {}

    /** @tentative-return-type */
    public static function enumCharTypes(callable $callback): void {}

    /** @tentative-return-type */
    public static function foldCase(
        int|string $codepoint,
        int $options = IntlChar::FOLD_CASE_DEFAULT,
    ): string|int|null {}

    /** @tentative-return-type */
    public static function forDigit(int $digit, int $base = 10): int {}

    /** @tentative-return-type */
    public static function getBidiPairedBracket(int|string $codepoint): string|int|null {}

    /** @tentative-return-type */
    public static function getBlockCode(int|string $codepoint): ?int {}

    /** @tentative-return-type */
    public static function getCombiningClass(int|string $codepoint): ?int {}

    /** @tentative-return-type */
    public static function getFC_NFKC_Closure(int|string $codepoint): string|false|null {}

    /** @tentative-return-type */
    public static function getIntPropertyMaxValue(int $property): int {}

    /** @tentative-return-type */
    public static function getIntPropertyMinValue(int $property): int {}

    /** @tentative-return-type */
    public static function getIntPropertyValue(int|string $codepoint, int $property): ?int {}

    /** @tentative-return-type */
    public static function getNumericValue(int|string $codepoint): ?float {}

    /** @tentative-return-type */
    public static function getPropertyEnum(string $alias): int {}

    /** @tentative-return-type */
    public static function getPropertyName(int $property, int $type = IntlChar::LONG_PROPERTY_NAME): string|false {}

    /** @tentative-return-type */
    public static function getPropertyValueEnum(int $property, string $name): int {}

    /** @tentative-return-type */
    public static function getPropertyValueName(
        int $property,
        int $value,
        int $type = IntlChar::LONG_PROPERTY_NAME,
    ): string|false {}

    /**
     * @return array{0: int<0, max>, 1: int<0, max>, 2: int<0, max>, 3: int<0, max>}
     * @tentative-return-type
     */
    public static function getUnicodeVersion(): array {}

    /** @tentative-return-type */
    public static function isalnum(int|string $codepoint): ?bool {}

    /** @tentative-return-type */
    public static function isalpha(int|string $codepoint): ?bool {}

    /** @tentative-return-type */
    public static function isbase(int|string $codepoint): ?bool {}

    /** @tentative-return-type */
    public static function isblank(int|string $codepoint): ?bool {}

    /** @tentative-return-type */
    public static function iscntrl(int|string $codepoint): ?bool {}

    /** @tentative-return-type */
    public static function isdefined(int|string $codepoint): ?bool {}

    /** @tentative-return-type */
    public static function isdigit(int|string $codepoint): ?bool {}

    /** @tentative-return-type */
    public static function isgraph(int|string $codepoint): ?bool {}

    /** @tentative-return-type */
    public static function isIDIgnorable(int|string $codepoint): ?bool {}

    /** @tentative-return-type */
    public static function isIDPart(int|string $codepoint): ?bool {}

    /** @tentative-return-type */
    public static function isIDStart(int|string $codepoint): ?bool {}

    /** @tentative-return-type */
    public static function isISOControl(int|string $codepoint): ?bool {}

    /** @tentative-return-type */
    public static function isJavaIDPart(int|string $codepoint): ?bool {}

    /** @tentative-return-type */
    public static function isJavaIDStart(int|string $codepoint): ?bool {}

    /** @tentative-return-type */
    public static function isJavaSpaceChar(int|string $codepoint): ?bool {}

    /** @tentative-return-type */
    public static function islower(int|string $codepoint): ?bool {}

    /** @tentative-return-type */
    public static function isMirrored(int|string $codepoint): ?bool {}

    /** @tentative-return-type */
    public static function isprint(int|string $codepoint): ?bool {}

    /** @tentative-return-type */
    public static function ispunct(int|string $codepoint): ?bool {}

    /** @tentative-return-type */
    public static function isspace(int|string $codepoint): ?bool {}

    /** @tentative-return-type */
    public static function istitle(int|string $codepoint): ?bool {}

    /** @tentative-return-type */
    public static function isUAlphabetic(int|string $codepoint): ?bool {}

    /** @tentative-return-type */
    public static function isULowercase(int|string $codepoint): ?bool {}

    /** @tentative-return-type */
    public static function isupper(int|string $codepoint): ?bool {}

    /** @tentative-return-type */
    public static function isUUppercase(int|string $codepoint): ?bool {}

    /** @tentative-return-type */
    public static function isUWhiteSpace(int|string $codepoint): ?bool {}

    /** @tentative-return-type */
    public static function isWhitespace(int|string $codepoint): ?bool {}

    /** @tentative-return-type */
    public static function isxdigit(int|string $codepoint): ?bool {}

    /** @tentative-return-type */
    public static function ord(int|string $character): ?int {}

    /** @tentative-return-type */
    public static function tolower(int|string $codepoint): string|int|null {}

    /** @tentative-return-type */
    public static function totitle(int|string $codepoint): string|int|null {}

    /** @tentative-return-type */
    public static function toupper(int|string $codepoint): string|int|null {}
}

#[Mago\AvailableSince(80100)]
class IntlDatePatternGenerator
{
    public function __construct(?string $locale = null) {}

    public static function create(?string $locale = null): ?IntlDatePatternGenerator {}

    public function getBestPattern(string $skeleton): string|false {}

    #[Mago\AvailableSince(80600)]
    public static function getSkeleton(string $pattern): string|false {}

    #[Mago\AvailableSince(80600)]
    public static function getBaseSkeleton(string $pattern): string|false {}
}
