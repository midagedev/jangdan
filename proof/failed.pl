# The functions whose goals are open, by what the prover printed: perl failed.pl LOG PROOFS
#
# Its errors are either about a function whose goals the tactic doesn't prove, or about a place in PROOFS where a goal is
# answered by hand, whose name begins with the function's. Any other means that the crate failed by something else.
use strict; use warnings;
my ($log, $proofs) = @ARGV;
open my $h, '<', $log or die "$log: $!\n";
my @lines = <$h>;
my $printed = grep { /^error: / && !/^error: can't read / } @lines;
my ($found) = map { /^found (\d+) errors$/ } @lines;
!defined $found || $found <= $printed or die "$log: $found errors, but only $printed are printed\n";
for my $n (0 .. $#lines) {
    next unless $lines[$n] =~ /^error: (.*)/;
    my $error = $1;
    next if $error =~ /^can't read .*\.theorem: /; # of the step after
    if ($error =~ /^`([^`]+)` has goals that /) { print "$1\n"; next }
    $error !~ /has no field|not in scope|has no .* that can be named/ && ($lines[$n + 1] // '') =~ /\/proofs\/([\w\/]+\.antt):(\d+):/
        or die "$log: not a goal: $error\n";
    my ($file, $line, $name) = ($1, $2);
    open my $f, '<', "$proofs/$file" or die "$proofs/$file: $!\n";
    while (<$f>) { $name = $1 if /^([a-z]\S*) .*=/ && $1 !~ /^(?:pub|from|mod)$/; last if $. == $line }
    defined $name or die "$log: nothing is answered at $file:$line\n";
    print "$name\n";
}
