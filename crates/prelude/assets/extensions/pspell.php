<?php

namespace PSpell {
    #[\Mago\AvailableSince(80100)]
    #[\Mago\NotCloneable]
    final class Dictionary
    {
        private function __construct() {}
    }

    #[\Mago\AvailableSince(80100)]
    #[\Mago\NotCloneable]
    final class Config
    {
        private function __construct() {}
    }
}

namespace {
    /**
     * @var int
     */
    const PSPELL_FAST = UNKNOWN;

    /**
     * @var int
     */
    const PSPELL_NORMAL = UNKNOWN;

    /**
     * @var int
     */
    const PSPELL_BAD_SPELLERS = UNKNOWN;

    /**
     * @var int
     */
    const PSPELL_RUN_TOGETHER = UNKNOWN;

    #[Mago\AvailableUntil(80099)]
    function pspell_new(
        string $language,
        string $spelling = '',
        string $jargon = '',
        string $encoding = '',
        int $mode = 0,
    ): int|false {}

    #[Mago\AvailableSince(80100)]
    function pspell_new(
        string $language,
        string $spelling = '',
        string $jargon = '',
        string $encoding = '',
        int $mode = 0,
    ): PSpell\Dictionary|false {}

    #[Mago\AvailableUntil(80099)]
    function pspell_new_personal(
        string $filename,
        string $language,
        string $spelling = '',
        string $jargon = '',
        string $encoding = '',
        int $mode = 0,
    ): int|false {}

    #[Mago\AvailableSince(80100)]
    function pspell_new_personal(
        string $filename,
        string $language,
        string $spelling = '',
        string $jargon = '',
        string $encoding = '',
        int $mode = 0,
    ): PSpell\Dictionary|false {}

    #[Mago\AvailableUntil(80099)]
    function pspell_new_config(int $config): int|false {}

    #[Mago\AvailableSince(80100)]
    function pspell_new_config(PSpell\Config $config): PSpell\Dictionary|false {}

    #[Mago\AvailableUntil(80099)]
    function pspell_check(int $dictionary, string $word): bool {}

    #[Mago\AvailableSince(80100)]
    function pspell_check(PSpell\Dictionary $dictionary, string $word): bool {}

    /**
     * @return array<int, string>|false
     * @refcount 1
     */
    #[Mago\AvailableUntil(80099)]
    function pspell_suggest(int $dictionary, string $word): array|false {}

    /**
     * @return array<int, string>|false
     * @refcount 1
     */
    #[Mago\AvailableSince(80100)]
    function pspell_suggest(PSpell\Dictionary $dictionary, string $word): array|false {}

    #[Mago\AvailableUntil(80099)]
    function pspell_store_replacement(int $dictionary, string $misspelled, string $correct): bool {}

    #[Mago\AvailableSince(80100)]
    function pspell_store_replacement(PSpell\Dictionary $dictionary, string $misspelled, string $correct): bool {}

    #[Mago\AvailableUntil(80099)]
    function pspell_add_to_personal(int $dictionary, string $word): bool {}

    #[Mago\AvailableSince(80100)]
    function pspell_add_to_personal(PSpell\Dictionary $dictionary, string $word): bool {}

    #[Mago\AvailableUntil(80099)]
    function pspell_add_to_session(int $dictionary, string $word): bool {}

    #[Mago\AvailableSince(80100)]
    function pspell_add_to_session(PSpell\Dictionary $dictionary, string $word): bool {}

    #[Mago\AvailableUntil(80099)]
    function pspell_clear_session(int $dictionary): bool {}

    #[Mago\AvailableSince(80100)]
    function pspell_clear_session(PSpell\Dictionary $dictionary): bool {}

    #[Mago\AvailableUntil(80099)]
    function pspell_save_wordlist(int $dictionary): bool {}

    #[Mago\AvailableSince(80100)]
    function pspell_save_wordlist(PSpell\Dictionary $dictionary): bool {}

    #[Mago\AvailableUntil(80099)]
    function pspell_config_create(
        string $language,
        string $spelling = '',
        string $jargon = '',
        string $encoding = '',
    ): int {}

    #[Mago\AvailableSince(80100)]
    function pspell_config_create(
        string $language,
        string $spelling = '',
        string $jargon = '',
        string $encoding = '',
    ): PSpell\Config {}

    #[Mago\AvailableUntil(80099)]
    function pspell_config_runtogether(int $config, bool $allow): bool {}

    #[Mago\AvailableSince(80100)]
    function pspell_config_runtogether(PSpell\Config $config, bool $allow): bool {}

    #[Mago\AvailableUntil(80099)]
    function pspell_config_mode(int $config, int $mode): bool {}

    #[Mago\AvailableSince(80100)]
    function pspell_config_mode(PSpell\Config $config, int $mode): bool {}

    #[Mago\AvailableUntil(80099)]
    function pspell_config_ignore(int $config, int $min_length): bool {}

    #[Mago\AvailableSince(80100)]
    function pspell_config_ignore(PSpell\Config $config, int $min_length): bool {}

    #[Mago\AvailableUntil(80099)]
    function pspell_config_personal(int $config, string $filename): bool {}

    #[Mago\AvailableSince(80100)]
    function pspell_config_personal(PSpell\Config $config, string $filename): bool {}

    #[Mago\AvailableUntil(80099)]
    function pspell_config_dict_dir(int $config, string $directory): bool {}

    #[Mago\AvailableSince(80100)]
    function pspell_config_dict_dir(PSpell\Config $config, string $directory): bool {}

    #[Mago\AvailableUntil(80099)]
    function pspell_config_data_dir(int $config, string $directory): bool {}

    #[Mago\AvailableSince(80100)]
    function pspell_config_data_dir(PSpell\Config $config, string $directory): bool {}

    #[Mago\AvailableUntil(80099)]
    function pspell_config_repl(int $config, string $filename): bool {}

    #[Mago\AvailableSince(80100)]
    function pspell_config_repl(PSpell\Config $config, string $filename): bool {}

    #[Mago\AvailableUntil(80099)]
    function pspell_config_save_repl(int $config, bool $save): bool {}

    #[Mago\AvailableSince(80100)]
    function pspell_config_save_repl(PSpell\Config $config, bool $save): bool {}
}
