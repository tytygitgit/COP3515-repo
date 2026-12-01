# Skill Name

University Equipment Rental System

## Purpose

This skill manages equipment inventory for the University Equipment Rental System (UERS). The application loads equipment records from an external text file, displays inventory information, allows employees to search for equipment by ID, and allows equipment to be rented during program execution.

## Project Version

Version 3.0

## Inputs

The program reads equipment information from a file named equipment.txt.

Each equipment record contains four comma-separated fields:

- Equipment ID
- Equipment Name
- Category
- Availability

Example:

1001,Laptop,Computer,true
1002,Camera,Photography,true
1003,Projector,Classroom,false

The program also accepts user commands:

SEARCH
RENT
DISPLAY
EXIT

When SEARCH is selected, the user enters:

- Equipment ID

When RENT is selected, the user enters:

- Equipment ID

## Processing Steps

1. Display the system title and version number.
2. Open the equipment.txt file.
3. Read all equipment records from the file.
4. Parse each record into individual fields.
5. Validate each equipment record.
6. Store valid inventory records in a Vector.
7. Display the inventory using display_inventory().
8. Allow the employee to enter commands.
9. Search for equipment using find_equipment().
10. Display equipment information when a matching ID is found.
11. Display "Equipment Not Found" when no matching ID exists.
12. Rent equipment using rent_equipment().
13. Update equipment availability when a rental is successful.
14. Prevent equipment from being rented multiple times.
15. Continue processing commands until EXIT is selected.
16. Terminate normally.

## Functions

display_inventory()

Displays all equipment currently stored in the inventory vector.

find_equipment()

Searches the inventory for a matching equipment ID and displays the equipment information if found.

rent_equipment()

Searches the inventory for a matching equipment ID. If available, the equipment is marked as rented. If unavailable, an appropriate message is displayed.

get_input()

Prompts the user for input and returns the entered value.

## Output

The program displays:

- System title
- Version number
- Equipment inventory
- Equipment search results
- Equipment rental status
- Updated availability information
- Error messages
- File loading errors

## Constraints

Only the following Rust concepts are used:

- Cargo
- Strings
- File input
- Vectors (Vec)
- Functions
- Loops
- for loops
- match statements
- if statements
- Tuples

The following features are not used:

- Structs
- Methods
- Smart pointers
- Borrowing beyond course coverage
- External crates
- Databases
- File saving
- Reservation queues
- Multiple users

## Data Storage

Equipment records are stored using a Vector containing tuples.

Each tuple contains:

(
    Equipment ID,
    Equipment Name,
    Category,
    Availability
)

Example:

(1001, "Laptop", "Computer", true)

## Error Handling

The program handles the following conditions:

- Missing equipment.txt file
- Invalid equipment records
- Invalid field counts
- Invalid equipment IDs
- Invalid availability values
- Equipment not found
- Attempting to rent unavailable equipment

When invalid data is encountered, an error message is displayed and processing continues when possible.

## Example Inventory Output

------------------------------------------------
University Equipment Rental System
Version 3.0
------------------------------------------------

Equipment Inventory

1001    Laptop      Computer      Available
1002    Camera      Photography   Available
1003    Projector   Classroom     Not Available

## Example Search Output

Equipment Found

ID:          1002
Name:        Camera
Category:    Photography
Status:      Available

## Example Rental Output

Rental Successful

Laptop has been rented.

## Example Already Rented Output

Equipment Not Available

Laptop is currently rented.

## Example Equipment Not Found Output

Equipment Not Found

## Example Invalid Record Output

ERROR: Invalid equipment record

## Example Missing File Output

ERROR

Unable to open equipment.txt

Please verify that the file exists.

## Future Enhancements

Future versions of the system may include:

- Returning equipment
- Adding equipment
- Editing equipment
- Deleting equipment
- Saving rentals to file
- Database integration
- User accounts
- Equipment reservations

These features are outside the scope of Version 3.0.
