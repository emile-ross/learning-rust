#[derive(Copy, Clone, PartialEq, Eq)]
enum Flag {
    Strict,
    Excludes,
    Includes,
    Absent,
    Unknown
}

#[derive(Copy, Clone, PartialEq, Eq)]
enum ParsingStates {
    UndefinedSearch,
    FlagSearch,
    LetterSearch,
    IndexSearch,
    FilenameSearch,
    WordSearch,
    ModeSearch,
    ListSearch
}

#[derive(Copy, Clone, PartialEq, Eq)]
enum ParsingModes {
    WordleAnswer,
    WordValidation,
    Undefined
}

fn main()
{
    let argv: Vec<String> = std::env::args().collect();
    let mut state : ParsingStates =  ParsingStates::ModeSearch;
    let mut mode : ParsingModes = ParsingModes::Undefined;
    let mut prev_flag_type : Flag =  Flag::Unknown;

    let mut data_ch: char = '\0';
    let mut data_idx: usize = 0;

    for (i, arg) in argv.iter().enumerate()
    { 
        match state
        {
            ParsingStates::FlagSearch | ParsingStates::ModeSearch => {
                if arg == "-i" || arg == "--includes"
                {
                    if mode == ParsingModes::Undefined
                    {
                        mode = ParsingModes::WordleAnswer
                    }

                    println!("Includes flag");
                    prev_flag_type = Flag::Includes;
                    state = ParsingStates::LetterSearch;
                }
                else if arg == "-a" || arg == "--absent"
                {
                    println!("Absent flag");
                    prev_flag_type = Flag::Absent;
                    state = ParsingStates::LetterSearch;
                }
                else if arg == "-s" || arg == "--strict"
                {
                    if mode == ParsingModes::Undefined
                    {
                        mode = ParsingModes::WordleAnswer
                    }
                    println!("Strict flag");
                    prev_flag_type = Flag::Strict;
                    state = ParsingStates::LetterSearch;
                }
                else if arg == "-x" || arg == "--excludes"
                {
                    if mode == ParsingModes::Undefined
                    {
                        mode = ParsingModes::WordleAnswer
                    }

                    println!("Excludes flag");
                    prev_flag_type = Flag::Excludes;
                    state = ParsingStates::LetterSearch;
                } else if arg == "-f" || arg == "--file" {
                    state = ParsingStates::FilenameSearch;
                    todo!("File searching is not implemented");
                }
                else if arg == "-w" || arg == "--word-list"
                {
                    state = ParsingStates::ListSearch;
                }
                else if arg == "-v" || arg == "--validate"
                {
                    state = ParsingStates::WordSearch;
                    mode = ParsingModes::WordValidation;
                    todo!("Word validation is not implemented");
                }
                else if arg == "--release" || arg == "--version"
                {
                    /* return the version number */
                    println!("wordle-solver version {}", env!("CARGO_PKG_VERSION"));
                    state = ParsingStates::UndefinedSearch;
                    std::process::exit(0);
                }
            },
            ParsingStates::UndefinedSearch => {
                println!("UndefinedSearch cannot be matched to a valid action");
            }
            ParsingStates::LetterSearch => {
                get_letter(&mut data_ch, arg.clone());

                match prev_flag_type {
                    Flag::Strict => state = ParsingStates::IndexSearch,
                    Flag::Excludes => state = ParsingStates::IndexSearch,
                    Flag::Includes => state = ParsingStates::FlagSearch,
                    Flag::Absent => state = ParsingStates::FlagSearch,
                    Flag::Unknown => println!("Unknown flag")
                }
            }, 
            ParsingStates::IndexSearch => {
                data_idx = arg.parse::<usize>() .expect("Invalid integer");
            
                state = ParsingStates::FlagSearch;

                println!("The index: {}", data_idx);
            },
            ParsingStates::FlagSearch => println!("Broken logic (state is FlagSearch)\n"), 
        
            ParsingStates::ListSearch => {
                println!("This is the word list: {}", arg);
            },
            _=> println!("Skip"),
        }
        println!("Arg: {} at {}", arg, i);
    }

    println!("index is : {}", data_idx);
}

fn get_letter(data_ch: &mut char, argument: String)
{
    let char_vec: Vec<char> = argument.chars().collect();
    *data_ch = char_vec[0];
}

fn debug_state_print(state: ParsingStates)
{
    let a : mut String = "Nothing".to_string();
    match state {
        ParsingStates::ListSearch => ,
        ParsingStates::FlagSearch => ,
        ParsingStates::IndexSearch => ,
        ParsingStates::UndefinedSearch => ,
    }
}
