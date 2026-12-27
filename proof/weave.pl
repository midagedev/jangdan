# Writes one file of the proof crate: a file of src/ as it is, with contracts put into it.
# usage: perl weave.pl SOURCE CONTRACTS [FROM TO]... > MODULE.rt
#
# The contracts' file has entries that are apart by an empty line. The first line of each is a line of the source, without
# its indentation and its ` {`, that has to be there once. The other lines are put after it: a function's clauses before
# its `{`, or before its `;` in a trait, and a struct's ghost fields before its `}`. Lines that start with `--` are comments.
# Nothing of the source is left out or changed but its tests, so what is proved is about the code that rustc compiles.
#
# The line `without Debug` takes the `Debug` that is derived for a struct away, so nothing is said of that one.
#
# Where methods of two types look the same, `impl TYPE: ` before the line says which.
#
# A line that rustfmt cuts into several is still one here.
#
# The entry `every METHOD of impl TYPE but NAME, NAME...`, where METHOD is `&self` or `&mut self`, puts its lines into each
# such method, before what else its own entry says.
#
# A trait and the impl of one can get lines too, which go before their `}`.
#
# Each FROM, which has to be in one place, is replaced by its TO, for a proof that has to fail.
use strict; use warnings;
my ($source, $contracts, @changes) = @ARGV;
sub text { my $f = shift; local $/; open my $h, '<', $f or die "$f: $!\n"; my $t = <$h>; $t // '' }
my $code = text($source);
$code =~ s/^#\[cfg\(test\)\]\nmod tests \{\n.*?^\}\n//ms;
while (my ($from, $to) = splice @changes, 0, 2) {
    my $count = () = $code =~ /\Q$from\E/g;
    $count == 1 or die "$source: '$from' is in $count places\n";
    $code =~ s/\Q$from\E/$to/;
}
my $ghosts = '';
my @every;
for my $entry (split /\n(?:[ \t]*\n)+/, -e $contracts ? text($contracts) : '') {
    my @lines = grep { !/^--/ && /\S/ } split /\n/, $entry;
    next unless @lines;
    my $head = shift @lines;
    if ($head =~ /^ghost \{/) { $ghosts .= join('', map "$_\n", $head, @lines); next }
    if ($head =~ /^every (&(?:mut )?self) of (impl .*?)(?: but (.*))?$/) {
        push @every, [$1, $2, { map { $_ => 1 } split /, /, $3 // '' }, join '', map "$_\n", @lines];
        next;
    }
    my $plain = grep { /^ *without Debug$/ } @lines;
    my $added = join '', map "$_\n", grep { !/^ *without Debug$/ } @lines;
    if ($head =~ /;$/) { # a trait's method
        chomp $added;
        my $count = $code =~ s/^([ ]*)\Q@{[substr $head, 0, -1]}\E;$/$1@{[substr $head, 0, -1]}\n$added;/mg;
        $count == 1 or die "$contracts: '$head' is in $count places\n";
        next;
    }
    if ($head =~ s/^(impl .*?): //) { # that method of this one
        my $impl = $1;
        $code =~ s/^(\Q$impl\E \{\n(?:(?!^\}).*\n)*?)([ ]+)\Q$head\E \{$/$1$2$head\n$added$2\{/m
            or die "$contracts: '$head' is not in '$impl'\n";
        next;
    }
    if ($head =~ /^(.*?fn \w+)\((.*?)\)((?: -> .*)?)$/ && $code !~ /^[ ]*\Q$head\E \{$/m) { # one that rustfmt has on several lines
        my ($name, $given, $back) = ($1, join(',\\s+', map quotemeta, split /, /, $2), $3);
        $code =~ s/^([ ]*)(\Q$name\E\(\n\s+$given,\n\s*\)\Q$back\E) \{$/$1$2\n$added$1\{/m
            or die "$contracts: '$head' is in no place\n";
        next;
    }
    my $count = () = $code =~ /^[ ]*\Q$head\E \{$/mg;
    $count == 1 or die "$contracts: '$head' is in $count places\n";
    if ($head =~ /\bstruct\b|\btrait\b|^impl\b/) {
        $code =~ s/^(\Q$head\E \{\n.*?)^\}/$1$added}/ms or die "$contracts: '$head' has no end\n";
        !$plain || $code =~ s/^#\[derive\(Debug\)\]\n(?=\Q$head\E \{$)//m || $code =~ s/^(#\[derive\([^\n]*?)(?:, Debug\b|\bDebug, )([^\n]*\)\]\n\Q$head\E \{)$/$1$2/m
            or die "$contracts: '$head' derives no Debug\n";
    } else {
        $code =~ s/^([ ]*)\Q$head\E \{$/$1$head\n$added$1\{/m;
    }
}
for (@every) {
    my ($self, $impl, $but, $added) = @$_;
    my ($count, $inside, $name, $out) = (0, 0, undef, '');
    for my $line (split /^/, $code) {
        $inside = 1 if $line eq "$impl {\n";
        $inside = 0 if $line eq "}\n";
        $name = $1 if $inside && $line =~ /^    (?:pub(?:\(\w+\))? )?fn (\w+)/;
        $name = undef if defined $name && $line =~ /^    .*fn \w+(?:<.*?>)?\(.+/ && $line !~ /\(\Q$self\E[,)]/;
        $name = undef if defined $name && $line =~ /^        &?(?:mut )?self,$/ && $line ne "        $self,\n";
        if (defined $name && $line =~ /^    (?:.*fn .*\(.+|\).*)$/) { # the end of what it takes and returns
            my $open = $line =~ s/ \{$//;
            if (!$but->{$name}) { $line .= $added; $count++ }
            $line .= "    {\n" if $open;
            $name = undef;
        }
        $out .= $line;
    }
    $count or die "$contracts: no $self in '$impl'\n";
    $code = $out;
}
my $inner = '';
$inner .= $1 while $code =~ s/\A(\/\/!.*\n|\s*\n)//;
print $inner, "#![dialect(Rust)]\n\n", $ghosts, $code;
