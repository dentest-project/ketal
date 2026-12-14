Feature: Fill a table parameter
  People allowed to write in a project fill the table parameters of the steps of its draft
  features. The cells of a table template column made of a fixture element can show fixtures the
  feature uses: each then follows the value its fixture gives to the property or association.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
    And Alice created the private project "Rocket"
    And Bob is a member of the project "Rocket" with the permission read
    And "root of Rocket" contains the folder "Specs"
    And "Specs" contains the feature "Sign up"
    And "Sign up" has the scenario "Signing up"
    And the project "Rocket" has the given step "I am signed in as {username}"
    And the project "Rocket" has the given step "an account exists"
    And the project "Rocket" has the when step "I open the dashboard"
    And the project "Rocket" has the then step "I see {message}"
    And the project "Rocket" has the given step "these people exist" with a table parameter
    And the scenario "Signing up" of "Sign up" uses the step "these people exist"
    And the scenario "Signing up" of "Sign up" uses the step "an account exists"
    And the project "Rocket" has the domain entity "Dentist" with the properties "surname: string"
    And the project "Rocket" has the domain entity "Patient" with the properties "email: string; age: integer?" and the associations "dentist: one Dentist as patients: many"
    And the domain entity "Dentist" has the fixture "Dr Martin" with the values "surname = Martin"
    And the domain entity "Patient" has the fixture "Ada" with the values "email = ada@example.com; age = 36" and the links "dentist = Dr Martin"
    And the domain entity "Patient" has the fixture "Grace" with the values "email = grace@example.com" and the links "dentist = Dr Martin"
    And the project "Rocket" has the given step "these visits are booked" with the table template "patient from Patient's email, doctor from Patient's dentist, room"
    And "Specs" contains the feature "Book a visit"
    And "Book a visit" has the scenario "Booking a visit"
    And the scenario "Booking a visit" of "Book a visit" uses the step "these visits are booked"
    And the feature "Book a visit" uses the fixture "Ada"
    And the feature "Book a visit" uses the fixture "Dr Martin"

  Scenario: Filling a table parameter
    Given I am signed in as Alice
    When I want to fill the table parameter with:
      | feature       | Sign up                      |
      | scenario step | Given these people exist     |
      | table         | username, role; alice, admin |
      | header row    | yes                          |
      | header column | no                           |
    Then the answer contains:
      | scenarios' steps' params                | username, role, alice, admin, nothing |
      | scenarios' steps' params' header row    | yes, nothing                          |
      | scenarios' steps' params' header column | no, nothing                           |

  Scenario: Showing fixtures in the cells of a table
    Given I am signed in as Alice
    When I want to fill the table parameter with:
      | feature       | Book a visit                                        |
      | scenario step | Given these visits are booked                       |
      | table         | patient, doctor, room; to choose, to choose, Room 2 |
      | header row    | yes                                                 |
      | header column | no                                                  |
      | fixture cells | Ada at row 1 column 0; Ada at row 1 column 1        |
    Then the answer contains:
      | scenarios' steps' params                            | patient, doctor, room, ada@example.com, Dr Martin, Room 2 |
      | scenarios' steps' params' fixture cells' fixture id | Ada, Ada                                                  |

  Scenario: The cells showing a fixture follow its revisions
    Given I am signed in as Alice
    When I want to fill the table parameter with:
      | feature       | Book a visit                                        |
      | scenario step | Given these visits are booked                       |
      | table         | patient, doctor, room; to choose, to choose, Room 2 |
      | header row    | yes                                                 |
      | header column | no                                                  |
      | fixture cells | Ada at row 1 column 0                               |
    And I want to revise a fixture with:
      | fixture            | Ada                     |
      | entity             | Patient                 |
      | name               | Ada                     |
      | property values    | email = ada@example.org |
      | association values | dentist = Dr Martin     |
    And I want to show the feature with:
      | feature | Book a visit |
    Then the answer contains:
      | scenarios' steps' params | patient, doctor, room, ada@example.org, to choose, Room 2 |

  Scenario: Filling the table again without its fixtures stops showing them
    Given I am signed in as Alice
    When I want to fill the table parameter with:
      | feature       | Book a visit                                        |
      | scenario step | Given these visits are booked                       |
      | table         | patient, doctor, room; to choose, to choose, Room 2 |
      | header row    | yes                                                 |
      | header column | no                                                  |
      | fixture cells | Ada at row 1 column 0                               |
    And I want to fill the table parameter with:
      | feature       | Book a visit                                               |
      | scenario step | Given these visits are booked                              |
      | table         | patient, doctor, room; someone@example.com, Dr Who, Room 2 |
      | header row    | yes                                                        |
      | header column | no                                                         |
    Then the answer contains:
      | scenarios' steps' params                | patient, doctor, room, someone@example.com, Dr Who, Room 2 |
      | scenarios' steps' params' fixture cells | nothing                                                    |

  Scenario: Only fixtures the feature uses can be shown
    Given I am signed in as Alice
    When I want to fill the table parameter with:
      | feature       | Book a visit                                        |
      | scenario step | Given these visits are booked                       |
      | table         | patient, doctor, room; to choose, to choose, Room 2 |
      | header row    | yes                                                 |
      | header column | no                                                  |
      | fixture cells | Grace at row 1 column 0                             |
    Then it fails because the fixture is not used in the feature

  Scenario: The fixture must be an example of the entity the column is about
    Given I am signed in as Alice
    When I want to fill the table parameter with:
      | feature       | Book a visit                                        |
      | scenario step | Given these visits are booked                       |
      | table         | patient, doctor, room; to choose, to choose, Room 2 |
      | header row    | yes                                                 |
      | header column | no                                                  |
      | fixture cells | Dr Martin at row 1 column 0                         |
    Then it fails because the fixture is not suited to the parameter

  Scenario: Only columns made of a fixture element show fixtures
    Given I am signed in as Alice
    When I want to fill the table parameter with:
      | feature       | Book a visit                                        |
      | scenario step | Given these visits are booked                       |
      | table         | patient, doctor, room; to choose, to choose, Room 2 |
      | header row    | yes                                                 |
      | header column | no                                                  |
      | fixture cells | Ada at row 1 column 2                               |
    Then it fails because the fixture is not suited to the parameter

  Scenario: Only cells of the table show fixtures
    Given I am signed in as Alice
    When I want to fill the table parameter with:
      | feature       | Book a visit                                        |
      | scenario step | Given these visits are booked                       |
      | table         | patient, doctor, room; to choose, to choose, Room 2 |
      | header row    | yes                                                 |
      | header column | no                                                  |
      | fixture cells | Ada at row 5 column 0                               |
    Then it fails because the fixture is not suited to the parameter

  Scenario: Only steps with a table parameter take one
    Given I am signed in as Alice
    When I want to fill the table parameter with:
      | feature       | Sign up               |
      | scenario step | And an account exists |
      | table         | username; alice       |
      | header row    | yes                   |
      | header column | no                    |
    Then it fails because the step parameter does not exist

  Scenario: Only draft features can be changed
    Given the feature "Sign up" is ready to dev
    And I am signed in as Alice
    When I want to fill the table parameter with:
      | feature       | Sign up                  |
      | scenario step | Given these people exist |
      | table         | username; alice          |
      | header row    | yes                      |
      | header column | no                       |
    Then it fails because the feature is not a draft

  Scenario: Members who may only read cannot change features
    Given I am signed in as Bob
    When I want to fill the table parameter with:
      | feature       | Sign up                  |
      | scenario step | Given these people exist |
      | table         | username; alice          |
      | header row    | yes                      |
      | header column | no                       |
    Then it fails because I am not allowed to write in the project

  Scenario: Archived projects cannot be changed
    Given the project "Rocket" is archived
    And I am signed in as Alice
    When I want to fill the table parameter with:
      | feature       | Sign up                  |
      | scenario step | Given these people exist |
      | table         | username; alice          |
      | header row    | yes                      |
      | header column | no                       |
    Then it fails because the project is archived
