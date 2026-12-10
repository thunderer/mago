<?php

function readline(?string $prompt = null): string|false {}

/**
 * @return string|int|bool|null|array{
 *   line_buffer: string,
 *   point: int,
 *   end: int,
 *   mark: int,
 *   done: int,
 *   pending_input: int,
 *   prompt: string,
 *   terminal_name: string,
 *   completion_append_character: string,
 *   completion_suppress_append: bool,
 *   erase_empty_line: int,
 *   library_version: string,
 *   readline_name: string,
 *   attempted_completion_over: int,
 * }
 */
function readline_info(?string $var_name = null, int|string|bool|null $value = null): int|string|bool|array|null {}

#[Mago\AvailableUntil(80499)]
function readline_add_history(string $prompt): bool {}

#[Mago\AvailableSince(80500)]
function readline_add_history(string $prompt): true {}

#[Mago\AvailableUntil(80499)]
function readline_clear_history(): bool {}

#[Mago\AvailableSince(80500)]
function readline_clear_history(): true {}

function readline_list_history(): array {}

function readline_read_history(?string $filename = null): bool {}

function readline_write_history(?string $filename = null): bool {}

#[Mago\AvailableUntil(80599)]
function readline_completion_function(callable $callback): bool {}

#[Mago\AvailableSince(80600)]
function readline_completion_function(callable $callback): true {}

#[Mago\AvailableUntil(80499)]
function readline_callback_handler_install(string $prompt, callable $callback): bool {}

#[Mago\AvailableSince(80500)]
function readline_callback_handler_install(string $prompt, callable $callback): true {}

function readline_callback_read_char(): void {}

function readline_callback_handler_remove(): bool {}

function readline_redisplay(): void {}

function readline_on_new_line(): void {}

const READLINE_LIB = 'readline';
