<?php

declare(strict_types=1);

namespace Mago\Mutate\Runtime;

use PHPUnit\Event\Code\Test;
use PHPUnit\TestRunner\TestResult\Facade;
use PHPUnit\TestRunner\TestResult\Issues\Issue;
use PHPUnit\TextUI\Configuration\Configuration;
use Throwable;

use function is_array;
use function method_exists;
use function reset;

final class Issues
{
    private const KINDS = [
        'Warning' => ['phpWarnings', 'warnings'],
        'Notice' => ['phpNotices', 'notices'],
        'Deprecation' => ['phpDeprecations', 'deprecations'],
        'Risky' => ['testConsideredRiskyEvents'],
        'PhpunitWarning' => ['testTriggeredPhpunitWarningEvents', 'testRunnerTriggeredWarningEvents'],
        'PhpunitNotice' => ['testTriggeredPhpunitNoticeEvents', 'testRunnerTriggeredNoticeEvents'],
        'PhpunitDeprecation' => ['testTriggeredPhpunitDeprecationEvents', 'testRunnerTriggeredDeprecationEvents'],
        'Incomplete' => ['testMarkedIncompleteEvents'],
        'Skipped' => ['testSkippedEvents'],
    ];

    public static function findTest(Configuration $configuration): ?string
    {
        try {
            $result = Facade::result();
            foreach (self::KINDS as $kind => $methods) {
                if (!self::fails($configuration, $kind)) {
                    continue;
                }

                foreach ($methods as $method) {
                    $issues = method_exists($result, $method) ? $result->{$method}() : [];
                    if ($issues !== []) {
                        return self::getTest($issues);
                    }
                }
            }
        } catch (Throwable) {
        }

        return null;
    }

    private static function fails(Configuration $configuration, string $kind): bool
    {
        $is_set = static fn(string $method): bool => method_exists($configuration, $method) && $configuration->{$method}();

        return !$is_set("doNotFailOn$kind") && ($is_set("failOn$kind") || $is_set('failOnAllIssues'));
    }

    /** @param non-empty-array<mixed> $issues */
    private static function getTest(array $issues): ?string
    {
        $issue = reset($issues);
        if (is_array($issue)) {
            $issue = reset($issue);
        }

        if ($issue instanceof Issue) {
            $tests = $issue->triggeringTests();
            $test = reset($tests)['test'] ?? null;
        } else {
            $test = method_exists($issue, 'test') ? $issue->test() : null;
        }

        return $test instanceof Test ? Names::getId($test) : null;
    }
}
