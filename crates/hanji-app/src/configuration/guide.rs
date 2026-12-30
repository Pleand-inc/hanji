use std::path::Path;

#[cfg(windows)]
use hanji_system::distributions::as_a_distribution_names;

#[cfg(windows)]
use crate::holder::installation::as_one_word_of_a_posix_shell;
use crate::holder::installation::quoted_for_the_shell;

pub const FILE_OF_THE_GUIDE: &str = "AGENTS.md";
pub const FILE_THAT_POINTS_TO_THE_GUIDE: &str = "CLAUDE.md";
pub const POINTS_TO_THE_GUIDE: &str = "@AGENTS.md\n";

const PLACE_OF_THE_PROGRAM: &str = "{program}";
const TEXT: &str = "\
# hanji의 설정

이 폴더에는 터미널 앱 hanji의 설정이 있어요. 값, 색, 크기, 단축키는 한 줄에 하나씩 쓰고, 함수, 화면의 부분, 명령은 Scheme과 비슷한 언어로 써요.

- 값, 색, 크기, 단축키는 `hanjirc`에 써 주세요. `set font-size 15`나 `bind cmd+k new-tab`처럼 한 줄에 하나씩 쓰고, 파일이 없으면 만들어 주세요.
- 함수, 화면의 부분, 명령은 `init.scm`이나 `init.scm`이 `(load \"파일.scm\")`으로 읽는 파일에 써 주세요.
- `settings.scm`은 창의 설정 화면이 쓰는 파일이에요. 고치지 말아 주세요. 이 파일에 있는 옵션을 `hanjirc`에서도 정하면 그 줄이 빠지고, 다른 파일에서도 정하면 설정이 적용되지 않아요.
- `hanjirc`에 쓸 수 있는 줄은 `{program} lines`가 기본값과 함께 보여 줘요.
- Scheme 파일에 쓸 수 있는 이름은 `{program} names`가 보여 줘요. `{program} names bind-key`처럼 이름을 붙이면 그 이름의 설명만 보여 줘요.
- 고친 뒤에는 `{program} check`로 시험해 주세요. 잘못된 곳이 있으면 파일과 줄을 알려 줘요.
- 저장한 파일은 바로 적용돼요. `hanjirc`의 잘못된 줄은 빠지고 나머지 줄이 적용돼요. Scheme 파일이 잘못되면 아무것도 적용되지 않고, 앞의 설정이 그대로 남아요.
";
const TEXT_BEFORE_THE_FILE_OF_LINES: &str = "\
# hanji의 설정

이 폴더에는 터미널 앱 hanji의 설정이 있어요. 창의 모양, 단축키, 명령, 옵션을 Scheme과 비슷한 언어로 정해요.

- 바꿀 내용은 `init.scm`이나 `init.scm`이 `(load \"파일.scm\")`으로 읽는 파일에 써 주세요.
- `settings.scm`은 창의 설정 화면이 쓰는 파일이에요. 고치지 말아 주세요. 이 파일에 있는 옵션을 다른 파일에서도 정하면 설정이 적용되지 않아요.
- 쓸 수 있는 이름은 `{program} names`가 보여 줘요. `{program} names bind-key`처럼 이름을 붙이면 그 이름의 설명만 보여 줘요.
- 고친 뒤에는 `{program} check`로 시험해 주세요. 잘못된 곳이 있으면 파일과 줄을 알려 줘요.
- 저장한 파일은 바로 적용돼요. 잘못된 설정은 적용되지 않고, 앞의 설정이 그대로 남아요.
";

#[cfg(windows)]
const LINE_FOR_WSL: &str =
    "- WSL 안에서는 위의 명령에 있는 프로그램 경로 대신 `{program}`를 써 주세요.\n";

#[cfg(windows)]
fn line_for_wsl_naming(program: &Path) -> String {
    program
        .to_str()
        .and_then(as_a_distribution_names)
        .map_or_default(|named| {
            let word = as_one_word_of_a_posix_shell(Path::new(&named));
            LINE_FOR_WSL.replace(PLACE_OF_THE_PROGRAM, &word)
        })
}

#[cfg(unix)]
const fn line_for_wsl_naming(_program: &Path) -> String {
    String::new()
}

#[must_use]
pub fn guide_naming(program: &Path) -> String {
    let named = quoted_for_the_shell(program);
    TEXT.replace(PLACE_OF_THE_PROGRAM, &named) + &line_for_wsl_naming(program)
}

fn quoted_program_in(text: &str, template: &str) -> Option<String> {
    let mut pieces = template.split(PLACE_OF_THE_PROGRAM);
    let (before, after) = (pieces.next()?, pieces.next()?);
    let (quoted, _) = text.strip_prefix(before)?.split_once(after)?;
    Some(quoted.to_owned())
}

fn is_written_from(template: &str, text: &str) -> bool {
    quoted_program_in(text, template)
        .is_some_and(|quoted| template.replace(PLACE_OF_THE_PROGRAM, &quoted) == text)
}

#[cfg(windows)]
fn has_the_line_for_wsl_of_its_program(text: &str) -> bool {
    quoted_program_in(text, TEXT)
        .is_some_and(|quoted| guide_naming(Path::new(quoted.trim_matches('"'))) == text)
}

#[cfg(unix)]
const fn has_the_line_for_wsl_of_its_program(_text: &str) -> bool {
    false
}

#[must_use]
pub fn is_a_guide_that_hanji_wrote(text: &str) -> bool {
    [TEXT, TEXT_BEFORE_THE_FILE_OF_LINES]
        .into_iter()
        .any(|template| is_written_from(template, text))
        || has_the_line_for_wsl_of_its_program(text)
}
