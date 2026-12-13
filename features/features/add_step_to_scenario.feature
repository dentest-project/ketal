Feature: Add a step to a scenario
  People allowed to write in a project add the steps of the project to the scenarios of its draft
  features. A step joins the steps of its kind, opening the group or following it with "And".
  Its parameters start with their name, their first choice or generated fake data, and its table
  with the header of its template and a first row.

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
    And the project "Rocket" has the given step "I am registered as {person ~ full name} with {mail ~ email}"
    And the project "Rocket" has the given step "these people exist" with the table template "name, role: admin | member, email ~ email, line ~ row index"
    And Alice created the private project "Shuttle"
    And the project "Shuttle" has the given step "a rocket is ready"

  Scenario: Adding steps in the order of their kind
    Given I am signed in as Alice
    When I want to add a step to scenario with:
      | feature  | Sign up                      |
      | scenario | Signing up                   |
      | step     | I am signed in as {username} |
    And I want to add a step to scenario with:
      | feature  | Sign up              |
      | scenario | Signing up           |
      | step     | I open the dashboard |
    And I want to add a step to scenario with:
      | feature  | Sign up         |
      | scenario | Signing up      |
      | step     | I see {message} |
    And I want to add a step to scenario with:
      | feature  | Sign up           |
      | scenario | Signing up        |
      | step     | an account exists |
    Then the answer contains:
      | scenarios' steps         | Given I am signed in as {username}, And an account exists, When I open the dashboard, Then I see {message} |
      | scenarios' steps' params | username, nothing, nothing, message                                                                        |

  Scenario: Parameters made of fake data are given generated values
    Given I am signed in as Alice
    When I want to add a step to scenario with:
      | feature  | Sign up                                                   |
      | scenario | Signing up                                                |
      | step     | I am registered as {person ~ full name} with {mail ~ email} |
    Then the answer contains:
      | scenarios' steps' params | fake full name, fake email |

  Scenario: A table template gives the table its header and a first row
    Given I am signed in as Alice
    When I want to add a step to scenario with:
      | feature  | Sign up            |
      | scenario | Signing up         |
      | step     | these people exist |
    Then the answer contains:
      | scenarios' steps' params | name, role, email, line, , admin, fake email, 1 |
      | scenarios' steps' params' header row | yes |

  Scenario: A table template made of fake data gives generated values to the first row
    Given I am signed in as Alice
    When I want to rewrite a step with:
      | step           | these people exist              |
      | sentence       | these people exist              |
      | table template | email ~ email, name ~ full name |
      | tags           | nothing                         |
    And I want to add a step to scenario with:
      | feature  | Sign up            |
      | scenario | Signing up         |
      | step     | these people exist |
    Then the answer contains:
      | scenarios' steps' params | email, name, fake email, fake full name |

  Scenario: Steps of another project cannot be used
    Given I am signed in as Alice
    When I want to add a step to scenario with:
      | feature  | Sign up           |
      | scenario | Signing up        |
      | step     | a rocket is ready |
    Then it fails because the step does not exist

  Scenario: Only draft features can be changed
    Given the feature "Sign up" is ready to dev
    And I am signed in as Alice
    When I want to add a step to scenario with:
      | feature  | Sign up         |
      | scenario | Signing up      |
      | step     | I see {message} |
    Then it fails because the feature is not a draft

  Scenario: Members who may only read cannot change features
    Given I am signed in as Bob
    When I want to add a step to scenario with:
      | feature  | Sign up         |
      | scenario | Signing up      |
      | step     | I see {message} |
    Then it fails because I am not allowed to write in the project

  Scenario: Archived projects cannot be changed
    Given the project "Rocket" is archived
    And I am signed in as Alice
    When I want to add a step to scenario with:
      | feature  | Sign up         |
      | scenario | Signing up      |
      | step     | I see {message} |
    Then it fails because the project is archived
