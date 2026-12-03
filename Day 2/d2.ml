let rec read_input file =
  match input_char file with
  | '\n' -> read_input file
  | c -> c :: read_input file
  | exception End_of_file -> []

let calculateLength l =
  let allPositions = [|'r'; 'o'; 'y'; 'g'; 'b'; 'v'|] in 
  let length = ref 0 in
  let index = ref 0 in
  let rec aux li =
    match li with
    | [] -> print_int !length
    | hd :: tl -> 
      if hd = allPositions.(!index) then 
        length := !length + 6 
      else 
        while hd <> allPositions.(!index) do 
          if !index >= 5 then 
            index := 0
          else 
            index := !index + 1;
          length := !length + 1;
        done;
      aux tl
  in
  aux l


let main () = 
  let l = read_input stdin in
  let pos = [|0; 0; 0; 0; 0; 0|] in
  let () = calculateLength l in
  let rec aux li =
  match li with 
  | [] -> ()
  | hd :: tl ->
    let () = 
      match hd with
      | 'r' -> pos.(0) <- pos.(0) + 1
      | 'o' -> pos.(1) <- pos.(1) + 1
      | 'y' -> pos.(2) <- pos.(2) + 1
      | 'g' -> pos.(3) <- pos.(3) + 1
      | 'b' -> pos.(4) <- pos.(4) + 1
      | _ -> pos.(5) <- pos.(5) + 1
    in
    aux tl
  in 
  aux l;
  let length = 6*pos.(4) + 4 + 6*(pos.(2)-1) + 5 + 6 * (pos.(1)-1) +  5 + 6 * (pos.(0)-1) + 5 + 6 * (pos.(5) -1) in 
  print_newline ();
  print_int length
let () = main () 
