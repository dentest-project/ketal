Feature: Create a step
  People allowed to write in a project create the steps used to write its scenarios.
  A step is a sentence made of words and parameters, and it can be tagged. Parameters and table
  template columns made of fake data always say which kind of data to generate.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
    And Alice created the private project "Rocket"
    And Alice created the private project "Shuttle"
    And Bob is a member of the project "Rocket" with the permission read
    And the project "Rocket" has the tag "smoke" coloured "#00ff00"
    And the project "Shuttle" has the tag "slow" coloured "#ff0000"

  Scenario: Creating a step with parameters
    Given I am signed in as Alice
    When I want to create a step with:
      | project          | Rocket                                                    |
      | type             | given                                                     |
      | extra param type | none                                                      |
      | sentence         | I am signed in as {username} with {status: active \| idle} |
      | tags             | smoke                                                     |
    Then the answer contains:
      | type              | given                                      |
      | parts             | I am signed in as, username, with, status |
      | parts' type       | sentence, param, sentence, param           |
      | parts' strategy   | nothing, free, nothing, choices            |
      | parts' priority   | 0, 1, 2, 3                                 |
      | tags              | smoke                                      |

  Scenario: The new step is listed with the steps of the project
    Given I am signed in as Alice
    When I want to create a step with:
      | project          | Rocket                                  |
      | type             | when                                    |
      | extra param type | table                                   |
      | sentence         | I fill the form with {name ~ full name} |
      | tags             | nothing                                 |
    And I want to list the project steps with:
      | project | Rocket |
    Then the answer lists:
      | type | extra param type | parts                    | parts' fake data type |
      | when | table            | I fill the form with, name | nothing, full name    |

  Scenario: A table template describes each column of the table
    Given I am signed in as Alice
    When I want to create a step with:
      | project          | Rocket                                                        |
      | type             | given                                                         |
      | extra param type | table                                                         |
      | sentence         | these people exist                                            |
      | table template   | name, role: admin \| member, email ~ email, line ~ row index |
      | tags             | nothing                                                       |
    And I want to list the project steps with:
      | project | Rocket |
    Then the answer lists:
      | parts              | extra param template' header | extra param template' strategy      |
      | these people exist | name, role, email, line      | free, choices, fake data, row index |

  Scenario: A table template column made of fake data keeps its kind of data
    Given I am signed in as Alice
    When I want to create a step with:
      | project          | Rocket                    |
      | type             | given                     |
      | extra param type | table                     |
      | sentence         | these people exist        |
      | table template   | email ~ email, name ~ full name |
      | tags             | nothing                   |
    Then the answer contains:
      | extra param template' fake data type | email, full name |

  Scenario: A parameter made of fake data needs a kind of data
    Given I am signed in as Alice
    When I want to create a step with:
      | project          | Rocket                   |
      | type             | given                    |
      | extra param type | none                     |
      | sentence         | I am signed in as {name ~} |
      | tags             | nothing                  |
    Then it fails because the fake data is without a kind

  Scenario: A table template column made of fake data needs a kind of data
    Given I am signed in as Alice
    When I want to create a step with:
      | project          | Rocket                  |
      | type             | given                   |
      | extra param type | table                   |
      | sentence         | these people exist      |
      | table template   | email ~ email, name ~   |
      | tags             | nothing                 |
    Then it fails because the fake data is without a kind

  Scenario: The tags must belong to the project
    Given I am signed in as Alice
    When I want to create a step with:
      | project          | Rocket          |
      | type             | given           |
      | extra param type | none            |
      | sentence         | an account exists |
      | tags             | slow            |
    Then it fails because the tag does not exist

  Scenario: The parts cannot be blank
    Given I am signed in as Alice
    When I want to create a step with:
      | project          | Rocket |
      | type             | given  |
      | extra param type | none   |
      | sentence         | {   }  |
      | tags             | nothing |
    Then it fails because the params are invalid

  Scenario: Members who may only read cannot create steps
    Given I am signed in as Bob
    When I want to create a step with:
      | project          | Rocket            |
      | type             | given             |
      | extra param type | none              |
      | sentence         | an account exists |
      | tags             | nothing           |
    Then it fails because I am not allowed to write in the project

  Scenario: Archived projects cannot be changed
    Given the project "Rocket" is archived
    And I am signed in as Alice
    When I want to create a step with:
      | project          | Rocket            |
      | type             | given             |
      | extra param type | none              |
      | sentence         | an account exists |
      | tags             | nothing           |
    Then it fails because the project is archived
