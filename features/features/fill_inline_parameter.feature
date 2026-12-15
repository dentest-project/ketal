Feature: Fill an inline parameter
  People allowed to write in a project fill the parameters of the steps of its draft features. A
  placeholder turns the scenario into an outline. A parameter made of a fixture
  element can show a fixture the feature uses instead of a content: it then follows the value the
  fixture gives to the property, or the names of the fixtures it links to for an association.
  When the parameter goes through an association to a property of the linked entity, it follows
  that property of the linked fixtures.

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
    And the scenario "Signing up" of "Sign up" uses the step "I am signed in as {username}"
    And the project "Rocket" has the domain entity "Dentist" with the properties "surname: string"
    And the project "Rocket" has the domain entity "Patient" with the properties "email: string; age: integer?" and the associations "dentist: one Dentist as patients: many"
    And the domain entity "Dentist" has the fixture "Dr Martin" with the values "surname = Martin"
    And the domain entity "Patient" has the fixture "Ada" with the values "email = ada@example.com; age = 36" and the links "dentist = Dr Martin"
    And the domain entity "Patient" has the fixture "Grace" with the values "email = grace@example.com" and the links "dentist = Dr Martin"
    And the project "Rocket" has the given step "the patient {address from Patient's email} is treated by {doctor from Patient's dentist}"
    And "Sign up" has the scenario "Booking a visit"
    And the scenario "Booking a visit" of "Sign up" uses the step "the patient {address from Patient's email} is treated by {doctor from Patient's dentist}"
    And the feature "Sign up" uses the fixture "Ada"
    And the feature "Sign up" uses the fixture "Dr Martin"

  Scenario: Filling an inline parameter
    Given I am signed in as Alice
    When I want to fill the inline parameter with:
      | feature       | Sign up                            |
      | scenario step | Given I am signed in as {username} |
      | step part     | username                           |
      | content       | alice                              |
    Then the answer contains:
      | scenarios' steps' params | alice, address, doctor |
      | scenarios' type          | regular, regular       |

  Scenario: A placeholder turns the scenario into an outline
    Given I am signed in as Alice
    When I want to fill the inline parameter with:
      | feature       | Sign up                            |
      | scenario step | Given I am signed in as {username} |
      | step part     | username                           |
      | placeholder   | username                           |
    Then the answer contains:
      | scenarios' steps' params | placeholder username, address, doctor |
      | scenarios' type          | outline, regular                      |
      | scenarios' examples      | username, nothing                     |

  Scenario: Showing a fixture in a parameter
    Given I am signed in as Alice
    When I want to fill the inline parameter with:
      | feature       | Sign up                                             |
      | scenario step | Given the patient {address} is treated by {doctor} |
      | step part     | address                                             |
      | fixture       | Ada                                                 |
    Then the answer contains:
      | scenarios' steps' params             | username, ada@example.com, doctor |
      | scenarios' steps' params' fixture id | nothing, Ada, nothing             |

  Scenario: An association shows the names of the linked fixtures
    Given I am signed in as Alice
    When I want to fill the inline parameter with:
      | feature       | Sign up                                             |
      | scenario step | Given the patient {address} is treated by {doctor} |
      | step part     | doctor                                              |
      | fixture       | Ada                                                 |
    Then the answer contains:
      | scenarios' steps' params | username, address, Dr Martin |

  Scenario: A parameter showing a fixture follows its revisions
    Given I am signed in as Alice
    When I want to fill the inline parameter with:
      | feature       | Sign up                                             |
      | scenario step | Given the patient {address} is treated by {doctor} |
      | step part     | address                                             |
      | fixture       | Ada                                                 |
    And I want to revise a fixture with:
      | fixture            | Ada                     |
      | entity             | Patient                 |
      | name               | Ada                     |
      | property values    | email = ada@example.org |
      | association values | dentist = Dr Martin     |
    And I want to show the feature with:
      | feature | Sign up |
    Then the answer contains:
      | scenarios' steps' params | username, ada@example.org, doctor |

  Scenario: A parameter showing a deleted fixture keeps the value it was given
    Given I am signed in as Alice
    When I want to fill the inline parameter with:
      | feature       | Sign up                                             |
      | scenario step | Given the patient {address} is treated by {doctor} |
      | step part     | address                                             |
      | fixture       | Ada                                                 |
    And I want to delete a fixture with:
      | fixture | Ada |
    And I want to show the feature with:
      | feature | Sign up |
    Then the answer contains:
      | scenarios' steps' params             | username, ada@example.com, doctor |
      | scenarios' steps' params' fixture id | nothing, nothing, nothing         |

  Scenario: Giving a content stops showing the fixture
    Given I am signed in as Alice
    When I want to fill the inline parameter with:
      | feature       | Sign up                                             |
      | scenario step | Given the patient {address} is treated by {doctor} |
      | step part     | address                                             |
      | fixture       | Ada                                                 |
    And I want to fill the inline parameter with:
      | feature       | Sign up                                             |
      | scenario step | Given the patient {address} is treated by {doctor} |
      | step part     | address                                             |
      | content       | someone@example.com                                 |
    Then the answer contains:
      | scenarios' steps' params             | username, someone@example.com, doctor |
      | scenarios' steps' params' fixture id | nothing, nothing, nothing             |

  Scenario: Only fixtures the feature uses can be shown
    Given I am signed in as Alice
    When I want to fill the inline parameter with:
      | feature       | Sign up                                             |
      | scenario step | Given the patient {address} is treated by {doctor} |
      | step part     | address                                             |
      | fixture       | Grace                                               |
    Then it fails because the fixture is not used in the feature

  Scenario: The fixture must be an example of the entity the parameter is about
    Given I am signed in as Alice
    When I want to fill the inline parameter with:
      | feature       | Sign up                                             |
      | scenario step | Given the patient {address} is treated by {doctor} |
      | step part     | address                                             |
      | fixture       | Dr Martin                                           |
    Then it fails because the fixture is not suited to the parameter

  Scenario: A parameter going through an association shows a property of the linked fixture
    Given the project "Rocket" has the then step "the visit is led by {name from Dentist's surname through Patient's dentist}"
    And the scenario "Signing up" of "Sign up" uses the step "the visit is led by {name from Dentist's surname through Patient's dentist}"
    And I am signed in as Alice
    When I want to fill the inline parameter with:
      | feature       | Sign up                           |
      | scenario step | Then the visit is led by {name} |
      | step part     | name                              |
      | fixture       | Ada                               |
    Then the answer contains:
      | scenarios' steps' params             | username, Martin, address, doctor |
      | scenarios' steps' params' fixture id | nothing, Ada, nothing, nothing    |

  Scenario: Only parameters made of a fixture element show fixtures
    Given I am signed in as Alice
    When I want to fill the inline parameter with:
      | feature       | Sign up                            |
      | scenario step | Given I am signed in as {username} |
      | step part     | username                           |
      | fixture       | Ada                                |
    Then it fails because the fixture is not suited to the parameter

  Scenario: Only parameters of the step can be filled
    Given I am signed in as Alice
    When I want to fill the inline parameter with:
      | feature       | Sign up                            |
      | scenario step | Given I am signed in as {username} |
      | step part     | message                            |
      | content       | Welcome                            |
    Then it fails because the step parameter does not exist

  Scenario: Only draft features can be changed
    Given the feature "Sign up" is ready to dev
    And I am signed in as Alice
    When I want to fill the inline parameter with:
      | feature       | Sign up                            |
      | scenario step | Given I am signed in as {username} |
      | step part     | username                           |
      | content       | alice                              |
    Then it fails because the feature is not a draft

  Scenario: Members who may only read cannot change features
    Given I am signed in as Bob
    When I want to fill the inline parameter with:
      | feature       | Sign up                            |
      | scenario step | Given I am signed in as {username} |
      | step part     | username                           |
      | content       | alice                              |
    Then it fails because I am not allowed to write in the project

  Scenario: Archived projects cannot be changed
    Given the project "Rocket" is archived
    And I am signed in as Alice
    When I want to fill the inline parameter with:
      | feature       | Sign up                            |
      | scenario step | Given I am signed in as {username} |
      | step part     | username                           |
      | content       | alice                              |
    Then it fails because the project is archived
