import Foundation

func getData() -> [String] {
    let content = try! String(contentsOfFile: "d4.txt", encoding: .utf8)

    return content.components(separatedBy: .newlines)
        .filter { !$0.isEmpty }
}

func barcode(_ data: [String]) { 
    var sum: Int = 0
    for line in data {
        let chars = Array(line)
        var current: [Character?] = [nil]
        while true {
            var valid = true
            for index in 0..<chars.count {
                let currentIndex = index % current.count
                if chars[index] == "?" {
                    continue
                } else if chars[index] != "?" && current[currentIndex] == nil {
                    current[currentIndex] = chars[index]
                } else if chars[index] != current[currentIndex] {
                    current = [Character?](repeating: nil, count: current.count+1)
                    valid = false
                    break
                }
            }
            if valid {
                sum += current.count
                break
            }
        }
    }
    print(sum)
}

func cleanData(_ data: [String]) -> [String] {
    return [data.joined()]
}

func main() {
    let data = getData()
    let cleanedData = cleanData(data)
    barcode(data)
    barcode(cleanedData)
}
 
let _ = main()