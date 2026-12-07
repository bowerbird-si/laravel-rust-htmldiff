<?php

// Runs every case in ../cases through ssddanbrown/htmldiff and writes ../fixtures/<group>.json with a
// provenance header.

declare(strict_types=1);

use Ssddanbrown\HtmlDiff\Diff;
use Ssddanbrown\HtmlDiff\WordSplitter;

require __DIR__ . '/vendor/autoload.php';

$casesDir = dirname(__DIR__) . '/cases';
$outDir = dirname(__DIR__) . '/fixtures';
@mkdir($outDir, 0o755, true);

$installed = json_decode((string) file_get_contents(__DIR__ . '/vendor/composer/installed.json'), true);
$versions = [];
foreach ($installed['packages'] ?? $installed as $package) {
    $versions[$package['name']] = $package['version'];
}
ksort($versions);

foreach (glob($casesDir . '/*.json') ?: [] as $file) {
    $group = basename($file, '.json');
    $cases = json_decode((string) file_get_contents($file), true, flags: JSON_THROW_ON_ERROR);
    $out = [];
    foreach ($cases['cases'] as $case) {
        $out[] = ['id' => $case['id'], 'out' => dispatch($case)];
    }
    $fixture = [
        'generated_by' => [
            'generator' => 'conformance/php/generate.php',
            'php' => PHP_VERSION,
            'pcre' => PCRE_VERSION,
            'packages' => $versions,
        ],
        'group' => $group,
        'cases' => $out,
    ];
    file_put_contents("$outDir/$group.json", json_encode($fixture, JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_THROW_ON_ERROR) . "\n");
}

/** @param array<string, mixed> $case */
function dispatch(array $case): mixed
{
    try {
        return match ($case['fn']) {
            'diff.execute' => !empty($case['large_attribute'])
                ? largeAttributeDiff()
                : Diff::excecute($case['old'], $case['new']),
            'diff.build' => buildDiff($case),
            'word_splitter.split' => WordSplitter::convertHtmlToListOfWords(
                $case['text'], $case['block_expressions'] ?? [],
            ),
            default => throw new InvalidArgumentException("unknown fn {$case['fn']}"),
        };
    } catch (Exception $error) {
        $prefix = 'One or more block expressions result in a text sequence that overlaps. Current expression: ';
        if (!str_starts_with($error->getMessage(), $prefix)) {
            throw $error;
        }
        // PHP does not expose the start offset in its exception.
        return ['error' => 'overlapping_block_expression', 'expression' => substr($error->getMessage(), strlen($prefix))];
    }
}

/** @param array<string, mixed> $case */
function buildDiff(array $case): string
{
    $diff = new Diff($case['old'], $case['new']);
    $diff->repeatingWordsAccuracy = $case['repeating_words_accuracy'] ?? $diff->repeatingWordsAccuracy;
    $diff->ignoreWhitespaceDifferences = $case['ignore_whitespace_differences'] ?? $diff->ignoreWhitespaceDifferences;
    $diff->orphanMatchThreshold = $case['orphan_match_threshold'] ?? $diff->orphanMatchThreshold;
    foreach ($case['block_expressions'] ?? [] as $expression) {
        $diff->addBlockExpression($expression);
    }
    return $diff->build();
}

function largeAttributeDiff(): string
{
    // Same payload as upstream HeavyContentTest. Store a digest to avoid a 200 KiB fixture.
    $payload = base64_encode(str_repeat('cattestingstring', 10000));
    return hash('sha256', Diff::excecute(
        '<p data-test="' . $payload . '">contnent</p>',
        '<p data-test="' . $payload . 'cat">contnent2</p>',
    ));
}
