Feature: Fill the examples of a scenario
  People allowed to write in a project fill the examples of the outlines of its draft features.
  Only the placeholders of the scenario get examples.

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

  Scenario: Filling examples
    Given I am signed in as Alice
    When I want to fill the inline parameter with:
      | feature       | Sign up                            |
      | scenario step | Given I am signed in as {username} |
      | step part     | username                           |
      | placeholder   | username                           |
    And I want to fill the examples with:
      | feature  | Sign up              |
      | scenario | Signing up           |
      | examples | username: alice, bob |
    Then the answer contains:
      | scenarios' examples         | username   |
      | scenarios' examples' values | alice, bob |

  Scenario: Examples without placeholders are left out
    Given I am signed in as Alice
    When I want to fill the inline parameter with:
      | feature       | Sign up                            |
      | scenario step | Given I am signed in as {username} |
      | step part     | username                           |
      | placeholder   | username                           |
    And I want to fill the examples with:
      | feature  | Sign up                                  |
      | scenario | Signing up                               |
      | examples | username: alice, bob; role: admin, guest |
    Then the answer contains:
      | scenarios' examples         | username   |
      | scenarios' examples' values | alice, bob |

  Scenario: Only draft features can be changed
    Given the feature "Sign up" is ready to dev
    And I am signed in as Alice
    When I want to fill the examples with:
      | feature  | Sign up         |
      | scenario | Signing up      |
      | examples | username: alice |
    Then it fails because the feature is not a draft

  Scenario: Members who may only read cannot change features
    Given I am signed in as Bob
    When I want to fill the examples with:
      | feature  | Sign up         |
      | scenario | Signing up      |
      | examples | username: alice |
    Then it fails because I am not allowed to write in the project

  Scenario: Archived projects cannot be changed
    Given the project "Rocket" is archived
    And I am signed in as Alice
    When I want to fill the examples with:
      | feature  | Sign up         |
      | scenario | Signing up      |
      | examples | username: alice |
    Then it fails because the project is archived
