Feature: Rewrite a step
  People allowed to write in a project rewrite its steps: their words, parameters, tags and
  table template. A parameter that a scenario uses cannot be removed, fake data always says
  which kind of data to generate, and a fixture element always names a property or an
  association of an entity of the project.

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
    And the project "Rocket" has the given step "I am signed in as {username}"
    And the project "Rocket" has the domain entity "Dentist" with the properties "surname: string"
    And the project "Rocket" has the domain entity "Patient" with the properties "email: string" and the associations "dentist: one Dentist as patients: many"
    And the project "Shuttle" has the domain entity "Pilot" with the properties "licence: string"

  Scenario: Rewriting a step
    Given I am signed in as Alice
    When I want to rewrite a step with:
      | step     | I am signed in as {username}              |
      | sentence | I am logged in as {username} on {device} |
      | tags     | smoke                                     |
    Then the answer contains:
      | type  | given                                      |
      | parts | I am logged in as, username, on, device   |
      | tags  | smoke                                      |

  Scenario: Rewriting the table template of a step
    Given the project "Rocket" has the given step "these people exist" with the table template "name"
    And I am signed in as Alice
    When I want to rewrite a step with:
      | step           | these people exist                      |
      | sentence       | these people exist                      |
      | table template | line ~ row index, role: admin \| member |
      | tags           | nothing                                 |
    Then the answer contains:
      | extra param template' header   | line, role         |
      | extra param template' strategy | row index, choices |

  Scenario: Turning a parameter into a fixture element
    Given I am signed in as Alice
    When I want to rewrite a step with:
      | step     | I am signed in as {username}                       |
      | sentence | I am signed in as {username from Patient's email} |
      | tags     | nothing                                            |
    Then the answer contains:
      | parts                             | I am signed in as, username |
      | parts' strategy                   | nothing, fixture element    |
      | parts' fixture element' member id | nothing, Patient's email    |

  Scenario: Turning a table template column into a fixture element
    Given the project "Rocket" has the given step "these people exist" with the table template "name"
    And I am signed in as Alice
    When I want to rewrite a step with:
      | step           | these people exist                |
      | sentence       | these people exist                |
      | table template | name from Patient's dentist       |
      | tags           | nothing                           |
    Then the answer contains:
      | extra param template' header                     | name              |
      | extra param template' strategy                   | fixture element   |
      | extra param template' fixture element' member id | Patient's dentist |

  Scenario: A fixture element belongs to an entity of the project
    Given I am signed in as Alice
    When I want to rewrite a step with:
      | step     | I am signed in as {username}                       |
      | sentence | I am signed in as {username from Pilot's licence} |
      | tags     | nothing                                            |
    Then it fails because the fixture element does not exist

  Scenario: A table template column made of fake data needs a kind of data
    Given the project "Rocket" has the given step "these people exist" with the table template "name ~ full name"
    And I am signed in as Alice
    When I want to rewrite a step with:
      | step           | these people exist |
      | sentence       | these people exist |
      | table template | name ~             |
      | tags           | nothing            |
    Then it fails because the fake data is without a kind

  Scenario: A parameter made of fake data needs a kind of data
    Given I am signed in as Alice
    When I want to rewrite a step with:
      | step     | I am signed in as {username}   |
      | sentence | I am signed in as {username ~} |
      | tags     | nothing                        |
    Then it fails because the fake data is without a kind

  Scenario: A parameter used in a scenario keeps its place
    Given "root of Rocket" contains the feature "Sign up"
    And "Sign up" has the scenario "Signing up"
    And the scenario "Signing up" of "Sign up" uses the step "I am signed in as {username}"
    And I am signed in as Alice
    When I want to rewrite a step with:
      | step     | I am signed in as {username}  |
      | sentence | I am logged in as {username} |
      | tags     | nothing                       |
    Then the answer contains:
      | parts | I am logged in as, username |

  Scenario: A parameter used in a scenario cannot be removed
    Given "root of Rocket" contains the feature "Sign up"
    And "Sign up" has the scenario "Signing up"
    And the scenario "Signing up" of "Sign up" uses the step "I am signed in as {username}"
    And I am signed in as Alice
    When I want to rewrite a step with:
      | step     | I am signed in as {username} |
      | sentence | I am signed in               |
      | tags     | nothing                      |
    Then it fails because the step part is used in scenarios

  Scenario: The tags must belong to the project
    Given I am signed in as Alice
    When I want to rewrite a step with:
      | step     | I am signed in as {username} |
      | sentence | I am signed in as {username} |
      | tags     | slow                         |
    Then it fails because the tag does not exist

  Scenario: Someone rewriting a step that does not exist
    Given the project "Shuttle" has the given step "an account exists"
    And I am signed in as Alice
    When I want to delete a step with:
      | step | an account exists |
    And I want to rewrite a step with:
      | step     | an account exists |
      | sentence | an account exists |
      | tags     | nothing           |
    Then it fails because the step does not exist

  Scenario: Members who may only read cannot rewrite steps
    Given I am signed in as Bob
    When I want to rewrite a step with:
      | step     | I am signed in as {username} |
      | sentence | I am signed in               |
      | tags     | nothing                      |
    Then it fails because I am not allowed to write in the project

  Scenario: Archived projects cannot be changed
    Given the project "Rocket" is archived
    And I am signed in as Alice
    When I want to rewrite a step with:
      | step     | I am signed in as {username} |
      | sentence | I am signed in               |
      | tags     | nothing                      |
    Then it fails because the project is archived
