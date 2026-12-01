#[derive(Copy, Clone)]

enum Flag
{
    Strict,
    Excludes,
    Includes,
    Absent,
    Unknown
}

enum ParsingStates 
{
    UndefinedSearch,
    FlagSearch,
    LetterSearch,
    IndexSearch,
    FilenameSearch,
    WordSearch,
    ModeSearch,
    ListSearch
}

fn main()
{
    let argv: Vec<String> = std::env::args().collect();
    let mut state : ParsingStates =  ParsingStates::UndefinedSearch;
    let mut prev_flag_type : Flag =  Flag::Unknown;

    let data_ch: char = '\0';
    let mut data_idx: usize = 0;

    for (i, arg) in argv.iter().enumerate()
    { 
        match state
        {
            ParsingStates::FlagSearch | ParsingStates::ModeSearch => {
                if arg == "-i" || arg == "--includes"
                {
                    println!("Includes flag");
                    prev_flag_type = Flag::Excludes;
                    state = ParsingStates::LetterSearch;
                }
                else if arg == "-a" || arg == "--absent"
                {
                    println!("Excludes flag");
                    prev_flag_type = Flag::Excludes;
                    state = ParsingStates::LetterSearch;
                }
                else if arg == "-x" || arg == "--strict"
                {
                    println!("Excludes flag");
                    prev_flag_type = Flag::Excludes;
                    state = ParsingStates::LetterSearch;
                }
                else if arg == "-x" || arg == "--excludes"
                {
                    println!("Excludes flag");
                    prev_flag_type = Flag::Excludes;
                    state = ParsingStates::LetterSearch;
                }
                else if arg == "-f" || arg == "--file"
                {
                    state = ParsingStates::FilenameSearch;
                }
                else if arg == "-w" || arg == "--word-list"
                {
                    state = ParsingStates::ListSearch;
                }
                else if arg == "-v" || arg == "--validate"
                {
                    state = ParsingStates::WordSearch;
                }
                else if arg == "--release" || arg == "--version"
                {
                    /* return the version number */
                    println!("wordle-solver version {}", env!("CARGO_PKG_VERSION"));
                    state = ParsingStates::UndefinedSearch;
                }
            },
            ParsingStates::UndefinedSearch => {

            }
            ParsingStates::LetterSearch => {
                get_letter(&data_ch, arg.clone());

                match prev_flag_type {
                    Flag::Strict => state = ParsingStates::IndexSearch,
                    Flag::Excludes => state = ParsingStates::IndexSearch,
                    Flag::Includes => ParsingStates::FlagSearch,
                    Flag::Absent => ParsingStates::FlagSearch,
                    Flag::Unknown => println!("Unknown flag")
                }
            }, 
            ParsingStates::IndexSearch => { 
                data_idx = arg.parse::<usize>().expect("Invalid integer");
                match prev_flag_type {
                    Flag::Strict => state = ParsingStates::IndexSearch,
                    Flag::Excludes => state = ParsingStates::IndexSearch,
                    Flag::Includes => state = println!("Logical error (index not needed)"),
                    Flag::Absent => state = println!("Logical error (index not needed)"),
                    Flag::Unknown => println!("Unknown flag")
                }
            },
            ParsingStates::FlagSearch => println!("Broken logic (state is FlagSearch)\n"), 
        
            ParsingStates::ListSearch => {
                println!("This is the word list: {}", arg);
            },
            ParsingStates::ModeSearch => {
            },
            _=> println!("Skip"),
        }
        println!("Arg: {} at {}", arg, i);
    }
}

fn get_letter(data_ch: &mut char, argument: String)
{
    let char_vec: Vec<char> = argument.chars().collect();
    *data_ch = char_vec[0];
}
