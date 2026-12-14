Feature: Use a fixture in a feature
  People allowed to write in a project say which fixtures its draft features use. The fixtures of
  a feature are shown entity by entity, in the order they were first used, each with the sentence
  that introduces them and the value of every property and association. Using a fixture also
  uses the fixtures it is linked to, placed before it, so that every name shown in an association
  is introduced first.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
    And Alice created the private project "Rocket"
    And Alice created the private project "Shuttle"
    And Bob is a member of the project "Rocket" with the permission read
    And "root of Rocket" contains the folder "Specs"
    And "Specs" contains the feature "Sign up"
    And the project "Rocket" has the domain entity "Dentist" with the properties "surname: string"
    And the project "Rocket" has the domain entity "Patient" with the properties "email: string; age: integer?" and the associations "dentist: one Dentist as patients: many"
    And the domain entity "Dentist" has the fixture "Dr Martin" with the values "surname = Martin"
    And the domain entity "Patient" has the fixture "Ada" with the values "email = ada@example.com; age = 36" and the links "dentist = Dr Martin"
    And the domain entity "Patient" has the fixture "Grace" with the values "email = grace@example.com" and the links "dentist = Dr Martin"
    And the project "Shuttle" has the domain entity "Planet"
    And the domain entity "Planet" has the fixture "Mars"

  Scenario: Using a fixture in a feature
    Given I am signed in as Alice
    When I want to use the fixture in the feature with:
      | feature | Sign up   |
      | fixture | Dr Martin |
    Then the answer contains:
      | fixture tables' entity   | Dentist                          |
      | fixture tables' sentence | there are the following dentists |
      | fixture tables' columns  | surname                          |
      | fixture tables' fixtures | Dr Martin                        |

  Scenario: Using a fixture first uses the fixtures it is linked to
    Given I am signed in as Alice
    When I want to use the fixture in the feature with:
      | feature | Sign up |
      | fixture | Ada     |
    Then the answer contains:
      | fixture tables' entity           | Dentist, Patient                                                   |
      | fixture tables' sentence         | there are the following dentists, there are the following patients |
      | fixture tables' fixtures         | Dr Martin, Ada                                                     |
      | fixture tables' fixtures' values | Martin, ada@example.com, 36, Dr Martin                             |

  Scenario: A linked fixture already used in the feature is kept as it is
    Given the feature "Sign up" uses the fixture "Dr Martin"
    And I am signed in as Alice
    When I want to use the fixture in the feature with:
      | feature | Sign up |
      | fixture | Grace   |
    Then the answer contains:
      | fixture tables' entity   | Dentist, Patient |
      | fixture tables' fixtures | Dr Martin, Grace |

  Scenario: Fixtures of the same entity are shown together
    Given the feature "Sign up" uses the fixture "Ada"
    And the feature "Sign up" uses the fixture "Dr Martin"
    And I am signed in as Alice
    When I want to use the fixture in the feature with:
      | feature | Sign up |
      | fixture | Grace   |
    Then the answer contains:
      | fixture tables' entity   | Patient, Dentist                                                  |
      | fixture tables' sentence | there are the following patients, there are the following dentists |
      | fixture tables' fixtures | Ada, Grace, Dr Martin                                             |

  Scenario: The sentence names the entity in the plural
    Given the project "Rocket" has the domain entity "Person"
    And the domain entity "Person" has the fixture "Linus"
    And I am signed in as Alice
    When I want to use the fixture in the feature with:
      | feature | Sign up |
      | fixture | Linus   |
    Then the answer contains:
      | fixture tables' sentence | there are the following people |

  Scenario: The fixtures of a feature follow their revisions
    Given the feature "Sign up" uses the fixture "Ada"
    And I am signed in as Alice
    When I want to revise a fixture with:
      | fixture            | Ada                               |
      | entity             | Patient                           |
      | name               | Ada Lovelace                      |
      | property values    | email = ada@example.org; age = 37 |
      | association values | dentist = Dr Martin               |
    And I want to show the feature with:
      | feature | Sign up |
    Then the answer contains:
      | fixture tables' fixtures         | Ada Lovelace                   |
      | fixture tables' fixtures' values | ada@example.org, 37, Dr Martin |

  Scenario: A deleted fixture leaves the features using it
    Given the feature "Sign up" uses the fixture "Ada"
    And I am signed in as Alice
    When I want to delete a fixture with:
      | fixture | Ada |
    And I want to show the feature with:
      | feature | Sign up |
    Then the answer contains:
      | fixture tables | nothing |

  Scenario: A fixture is used once in a feature
    Given the feature "Sign up" uses the fixture "Ada"
    And I am signed in as Alice
    When I want to use the fixture in the feature with:
      | feature | Sign up |
      | fixture | Ada     |
    Then it fails because the fixture is already used in the feature

  Scenario: The fixture must belong to the project
    Given I am signed in as Alice
    When I want to use the fixture in the feature with:
      | feature | Sign up |
      | fixture | Mars    |
    Then it fails because the domain fixture does not exist

  Scenario: Only draft features can be changed
    Given the feature "Sign up" is ready to dev
    And I am signed in as Alice
    When I want to use the fixture in the feature with:
      | feature | Sign up |
      | fixture | Ada     |
    Then it fails because the feature is not a draft

  Scenario: Members who may only read cannot change features
    Given I am signed in as Bob
    When I want to use the fixture in the feature with:
      | feature | Sign up |
      | fixture | Ada     |
    Then it fails because I am not allowed to write in the project

  Scenario: Archived projects cannot be changed
    Given the project "Rocket" is archived
    And I am signed in as Alice
    When I want to use the fixture in the feature with:
      | feature | Sign up |
      | fixture | Ada     |
    Then it fails because the project is archived
