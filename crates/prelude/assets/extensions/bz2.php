<?php

/**
 * @param string|resource $file
 * @return resource|false
 */
function bzopen($file, string $mode) {}

/**
 * @param resource $bz
 */
function bzread($bz, int $length = 1024): string|false {}

/**
 * @param resource $bz
 */
function bzwrite($bz, string $data, ?int $length = null): int|false {}

/**
 * @param resource $bz
 */
function bzflush($bz): bool {}

/**
 * @param resource $bz
 */
function bzclose($bz): bool {}

/**
 * @param resource $bz
 */
#[Mago\AvailableUntil(80099)]
function bzerrno($bz): int|false {}

/**
 * @param resource $bz
 */
#[Mago\AvailableSince(80100)]
function bzerrno($bz): int {}

/**
 * @param resource $bz
 */
#[Mago\AvailableUntil(80099)]
function bzerrstr($bz): string|false {}

/**
 * @param resource $bz
 */
#[Mago\AvailableSince(80100)]
function bzerrstr($bz): string {}

/**
 * @param resource $bz
 *
 */
#[Mago\AvailableUntil(80099)]
function bzerror($bz): array|false {}

/**
 * @param resource $bz
 *
 * @return array<string, int|string>
 */
#[Mago\AvailableSince(80100)]
function bzerror($bz): array {}

function bzcompress(string $data, int $block_size = 4, int $work_factor = 0): string|int {}

function bzdecompress(string $data, bool $use_less_memory = false): string|int|false {}
