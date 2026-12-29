<?php

declare(strict_types=1);

namespace Mago\Mutate\Runtime;

use DOMDocument;
use DOMElement;
use DOMXPath;

[, $phpunit, $path, $target, $mutant_target] = $argv;

$fail = static function (string $message): never {
    fwrite(STDERR, $message . "\n");

    exit(1);
};

$configuration = false;
if ($path !== '' && !is_dir($path)) {
    $configuration = realpath($path);
} else {
    $directory = $path === '' ? (string) getcwd() : $path;
    foreach (['phpunit.xml', 'phpunit.dist.xml', 'phpunit.xml.dist'] as $name) {
        if (is_file($directory . '/' . $name)) {
            $configuration = realpath($directory . '/' . $name);

            break;
        }
    }
}

if ($configuration === false) {
    $fail($path === '' ? 'There is no PHPUnit configuration file.' : "There is no PHPUnit configuration file at `{$path}`.");
}

$get_version = static function (string $script): string {
    $process = proc_open([PHP_BINARY, $script, '--version'], [1 => ['pipe', 'w'], 2 => ['redirect', 1]], $pipes);
    $output = (string) stream_get_contents($pipes[1]);
    proc_close($process);

    return (string) preg_replace('/\x1b\[[0-9;]*m/', '', $output);
};

$output = $get_version($phpunit);

if (preg_match('/^PHPUnit (\d+\.\S+)/m', $output, $matches) !== 1) {
    $fail("`{$phpunit}` does not report a PHPUnit version:\n{$output}");
}

if (!extension_loaded('dom')) {
    $fail('The `dom` extension of PHP is not available.');
}

libxml_use_internal_errors(true);
$document = new DOMDocument();
if (!$document->loadXML((string) file_get_contents($configuration), LIBXML_NONET) || $document->documentElement === null) {
    $fail("`{$configuration}` is not valid XML: " . trim((string) (libxml_get_last_error() ?: null)?->message));
}

$resolve = static function (string $path) use ($configuration): string {
    $path = trim($path);
    $absolute = preg_match('~^([/\\\\]|[a-zA-Z]:[/\\\\]|[a-z][a-z0-9+.-]*://)~i', $path) === 1;
    $path = $absolute ? $path : dirname($configuration) . '/' . $path;

    return realpath($path) ?: $path;
};

$root = $document->documentElement;
$xpath = new DOMXPath($document);
$test_paths = [];
foreach ($xpath->query('testsuites//directory | testsuites//file | testsuite//directory | testsuite//file') as $node) {
    $test_paths[] = $resolve($node->textContent);
}

$bootstrap = trim($root->getAttribute('bootstrap'));

foreach (iterator_to_array($xpath->query('@*[starts-with(name(), "stopOn")] | logging | coverage')) as $node) {
    if ($node instanceof DOMElement) {
        $node->parentNode->removeChild($node);
    } else {
        $root->removeAttribute($node->nodeName);
    }
}

$root->setAttribute('executionOrder', 'default');
$root->setAttribute('cacheResult', 'false');

foreach (['failOnWarning', 'failOnRisky'] as $name) {
    if (!$root->hasAttribute($name)) {
        $root->setAttribute($name, 'true');
    }
}

$extensions = $xpath->query('extensions')->item(0) ?? $root->appendChild($document->createElement('extensions'));
$extension = $document->createElement('bootstrap');
$extension->setAttribute('class', __NAMESPACE__ . '\\Extension');
$extensions->appendChild($extension);

if ($document->save($target) === false) {
    $fail("Failed to write `{$target}`.");
}

$extension->setAttribute('class', __NAMESPACE__ . '\\MutantExtension');
$root->removeAttribute('defaultTestSuite');
$stops = ['Error' => true, 'Failure' => true];
foreach (['Deprecation', 'Incomplete', 'Notice', 'Risky', 'Skipped', 'Warning'] as $issue) {
    $stops[$issue] = in_array('true', [$root->getAttribute("failOn{$issue}"), $root->getAttribute('failOnAllIssues')], true);
}

foreach (array_filter($stops) as $issue => $_) {
    $root->setAttribute("stopOn{$issue}", 'true');
}

foreach (iterator_to_array($xpath->query('testsuites | testsuite')) as $node) {
    $root->removeChild($node);
}

$test_suite = $document->createElement('testsuite');
$test_suite->setAttribute('name', 'mutant');
$test_suite->appendChild($document->createComment('tests'));
$root->appendChild($document->createElement('testsuites'))->appendChild($test_suite);

if ($document->save($mutant_target) === false) {
    $fail("Failed to write `{$mutant_target}`.");
}

echo json_encode([
    'phpunit_version' => $matches[1],
    'configuration' => $configuration,
    'bootstrap' => $bootstrap === '' ? null : $resolve($bootstrap),
    'test_paths' => array_values(array_unique($test_paths)),
], JSON_THROW_ON_ERROR | JSON_INVALID_UTF8_SUBSTITUTE | JSON_UNESCAPED_SLASHES);
